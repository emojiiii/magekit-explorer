//! Thumbnail cache implementation

use lru::LruCache;
use magekit_core::paths::AppPaths;
use magekit_core::Result;
use parking_lot::Mutex;
use sha2::{Digest, Sha256};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use tracing::{debug, warn};

use crate::generator::ThumbnailData;

/// Cache key combining path, mtime, and size
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CacheKey {
    pub path_hash: String,
    pub mtime: SystemTime,
    pub size: u32,
}

impl CacheKey {
    pub fn new(path: &Path, size: u32) -> Result<Self> {
        let metadata = std::fs::metadata(path)?;
        let mtime = metadata.modified()?;

        // Hash the path
        let mut hasher = Sha256::new();
        hasher.update(path.to_string_lossy().as_bytes());
        let path_hash = hex::encode(hasher.finalize());

        Ok(Self {
            path_hash,
            mtime,
            size,
        })
    }

    pub fn disk_filename(&self) -> String {
        format!("{}_{}.thumb", self.path_hash, self.size)
    }
}

/// Memory cache using LRU
pub struct MemoryCache {
    cache: Mutex<LruCache<CacheKey, ThumbnailData>>,
}

impl MemoryCache {
    pub fn new(capacity_mb: usize) -> Self {
        // Estimate ~4KB per thumbnail on average
        let capacity = (capacity_mb * 1024 * 1024) / 4096;
        let capacity = NonZeroUsize::new(capacity).unwrap_or(NonZeroUsize::new(1000).unwrap());

        Self {
            cache: Mutex::new(LruCache::new(capacity)),
        }
    }

    pub fn get(&self, key: &CacheKey) -> Option<ThumbnailData> {
        self.cache.lock().get(key).cloned()
    }

    pub fn put(&self, key: CacheKey, data: ThumbnailData) {
        self.cache.lock().put(key, data);
    }

    pub fn clear(&self) {
        self.cache.lock().clear();
    }
}

/// Disk cache
pub struct DiskCache {
    cache_dir: PathBuf,
}

impl DiskCache {
    pub fn new() -> Result<Self> {
        let cache_dir = AppPaths::thumbnails_dir();
        std::fs::create_dir_all(&cache_dir)?;

        Ok(Self { cache_dir })
    }

    pub fn get(&self, key: &CacheKey) -> Option<ThumbnailData> {
        let path = self.cache_dir.join(key.disk_filename());

        if !path.exists() {
            return None;
        }

        // Check if cache is still valid (file hasn't been modified)
        if let Ok(metadata) = std::fs::metadata(&path) {
            if let Ok(cache_mtime) = metadata.modified() {
                if cache_mtime < key.mtime {
                    // Cache is stale
                    debug!("Stale cache for {:?}", path);
                    let _ = std::fs::remove_file(&path);
                    return None;
                }
            }
        }

        // Read cached thumbnail
        match std::fs::read(&path) {
            Ok(data) => {
                // Deserialize (simple format: width(4) + height(4) + rgba_data)
                if data.len() < 8 {
                    warn!("Invalid cache file: {:?}", path);
                    return None;
                }

                let width = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
                let height = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
                let pixel_data = data[8..].to_vec();

                if pixel_data.len() != (width * height * 4) as usize {
                    warn!("Invalid cache data size: {:?}", path);
                    return None;
                }

                Some(ThumbnailData {
                    width,
                    height,
                    data: pixel_data,
                })
            }
            Err(e) => {
                warn!("Failed to read cache file {:?}: {}", path, e);
                None
            }
        }
    }

    pub fn put(&self, key: &CacheKey, data: &ThumbnailData) -> Result<()> {
        let path = self.cache_dir.join(key.disk_filename());

        // Serialize (simple format: width(4) + height(4) + rgba_data)
        let mut bytes = Vec::with_capacity(8 + data.data.len());
        bytes.extend_from_slice(&data.width.to_le_bytes());
        bytes.extend_from_slice(&data.height.to_le_bytes());
        bytes.extend_from_slice(&data.data);

        std::fs::write(&path, bytes)?;
        Ok(())
    }

    pub fn clear(&self) -> Result<()> {
        for entry in std::fs::read_dir(&self.cache_dir)? {
            let entry = entry?;
            if entry.path().extension().and_then(|s| s.to_str()) == Some("thumb") {
                std::fs::remove_file(entry.path())?;
            }
        }
        Ok(())
    }
}

impl Default for DiskCache {
    fn default() -> Self {
        Self::new().expect("Failed to create disk cache")
    }
}

impl Clone for ThumbnailData {
    fn clone(&self) -> Self {
        Self {
            width: self.width,
            height: self.height,
            data: self.data.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_memory_cache() {
        let cache = MemoryCache::new(10);

        let key = CacheKey {
            path_hash: "test".to_string(),
            mtime: SystemTime::now(),
            size: 64,
        };

        let data = ThumbnailData {
            width: 64,
            height: 64,
            data: vec![0; 64 * 64 * 4],
        };

        cache.put(key.clone(), data.clone());
        let retrieved = cache.get(&key).unwrap();

        assert_eq!(retrieved.width, 64);
        assert_eq!(retrieved.height, 64);
    }
}
