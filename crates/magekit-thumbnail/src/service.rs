//! Thumbnail service - main API

use async_channel::{Receiver, Sender};
use magekit_core::Result;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use tracing::{debug, error, instrument};

use crate::cache::{CacheKey, DiskCache, MemoryCache};
use crate::generator::{ImageGenerator, ThumbnailData, ThumbnailGenerator};

/// Thumbnail size presets
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThumbnailSize {
    Small,   // 64x64
    Medium,  // 128x128
    Large,   // 256x256
    Preview, // 512x512
}

impl ThumbnailSize {
    pub fn pixels(&self) -> u32 {
        match self {
            ThumbnailSize::Small => 64,
            ThumbnailSize::Medium => 128,
            ThumbnailSize::Large => 256,
            ThumbnailSize::Preview => 512,
        }
    }
}

/// Thumbnail request
#[derive(Debug, Clone)]
pub struct ThumbnailRequest {
    pub path: std::path::PathBuf,
    pub size: ThumbnailSize,
}

/// Thumbnail handle for tracking requests
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ThumbnailHandle(u64);

/// Thumbnail result
#[derive(Debug, Clone)]
pub enum ThumbnailResult {
    Ready(ThumbnailData),
    Pending,
    Failed(String),
    Cancelled,
}

/// Thumbnail service
pub struct ThumbnailService {
    memory_cache: Arc<MemoryCache>,
    disk_cache: Arc<DiskCache>,
    generators: Vec<Box<dyn ThumbnailGenerator>>,
    next_handle: Arc<Mutex<u64>>,
    pending: Arc<Mutex<HashMap<ThumbnailHandle, ThumbnailRequest>>>,
    tx: Sender<(ThumbnailHandle, ThumbnailRequest)>,
    rx: Receiver<(ThumbnailHandle, ThumbnailRequest)>,
    results: Arc<Mutex<HashMap<ThumbnailHandle, ThumbnailResult>>>,
}

impl ThumbnailService {
    pub fn new(memory_cache_mb: usize) -> Result<Self> {
        let (tx, rx) = async_channel::unbounded();

        let mut generators: Vec<Box<dyn ThumbnailGenerator>> = Vec::new();
        generators.push(Box::new(ImageGenerator::new()));

        #[cfg(target_os = "macos")]
        {
            use crate::quicklook::QuickLookGenerator;
            generators.push(Box::new(QuickLookGenerator::new()));
        }

        Ok(Self {
            memory_cache: Arc::new(MemoryCache::new(memory_cache_mb)),
            disk_cache: Arc::new(DiskCache::new()?),
            generators,
            next_handle: Arc::new(Mutex::new(0)),
            pending: Arc::new(Mutex::new(HashMap::new())),
            tx,
            rx,
            results: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    /// Request a thumbnail
    pub fn request(&self, path: impl AsRef<Path>, size: ThumbnailSize) -> ThumbnailHandle {
        let path = path.as_ref().to_path_buf();
        let handle = self.next_handle();

        let request = ThumbnailRequest {
            path: path.clone(),
            size,
        };

        // Check memory cache first
        if let Ok(key) = CacheKey::new(&path, size.pixels()) {
            if let Some(data) = self.memory_cache.get(&key) {
                debug!("Memory cache hit for {:?}", path);
                self.results
                    .lock()
                    .insert(handle, ThumbnailResult::Ready(data));
                return handle;
            }

            // Check disk cache
            if let Some(data) = self.disk_cache.get(&key) {
                debug!("Disk cache hit for {:?}", path);
                self.memory_cache.put(key, data.clone());
                self.results
                    .lock()
                    .insert(handle, ThumbnailResult::Ready(data));
                return handle;
            }
        }

        // Queue for generation
        self.pending.lock().insert(handle, request.clone());
        self.results
            .lock()
            .insert(handle, ThumbnailResult::Pending);
        let _ = self.tx.try_send((handle, request));

        handle
    }

    /// Cancel a thumbnail request
    pub fn cancel(&self, handle: ThumbnailHandle) {
        self.pending.lock().remove(&handle);
        self.results
            .lock()
            .insert(handle, ThumbnailResult::Cancelled);
    }

    /// Get thumbnail result
    pub fn get_result(&self, handle: ThumbnailHandle) -> Option<ThumbnailResult> {
        self.results.lock().get(&handle).cloned()
    }

    /// Clear all caches
    pub fn clear_cache(&self) -> Result<()> {
        self.memory_cache.clear();
        self.disk_cache.clear()?;
        Ok(())
    }

    /// Start processing thumbnail requests
    pub async fn start_processing(&self) {
        let rx = self.rx.clone();
        let memory_cache = self.memory_cache.clone();
        let disk_cache = self.disk_cache.clone();
        let results = self.results.clone();
        let pending = self.pending.clone();

        // Clone generators (we need to move them into the task)
        let generators = self.generators.iter().map(|_| ImageGenerator::new()).collect::<Vec<_>>();

        tokio::spawn(async move {
            while let Ok((handle, request)) = rx.recv().await {
                // Check if cancelled
                if !pending.lock().contains_key(&handle) {
                    continue;
                }

                let result = Self::generate_thumbnail(&generators, &request).await;

                match result {
                    Ok(data) => {
                        // Cache the result
                        if let Ok(key) = CacheKey::new(&request.path, request.size.pixels()) {
                            memory_cache.put(key.clone(), data.clone());
                            let _ = disk_cache.put(&key, &data);
                        }

                        results.lock().insert(handle, ThumbnailResult::Ready(data));
                    }
                    Err(e) => {
                        error!("Failed to generate thumbnail: {}", e);
                        results
                            .lock()
                            .insert(handle, ThumbnailResult::Failed(e.to_string()));
                    }
                }

                pending.lock().remove(&handle);
            }
        });
    }

    #[instrument(skip_all, fields(path = %request.path.display()))]
    async fn generate_thumbnail(
        generators: &[ImageGenerator],
        request: &ThumbnailRequest,
    ) -> Result<ThumbnailData> {
        for generator in generators {
            if generator.can_generate(&request.path) {
                return generator.generate(&request.path, request.size.pixels());
            }
        }

        Err(magekit_core::Error::Thumbnail(
            "No generator available for this file type".to_string(),
        ))
    }

    fn next_handle(&self) -> ThumbnailHandle {
        let mut next = self.next_handle.lock();
        let handle = ThumbnailHandle(*next);
        *next += 1;
        handle
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[tokio::test]
    async fn test_thumbnail_service() {
        let service = ThumbnailService::new(10).unwrap();
        service.start_processing().await;

        // Create a test image
        let mut file = NamedTempFile::new().unwrap();
        let img = image::RgbaImage::from_fn(100, 100, |_, _| image::Rgba([255, 0, 0, 255]));
        img.save_with_format(file.path(), image::ImageFormat::Png)
            .unwrap();

        let handle = service.request(file.path(), ThumbnailSize::Small);

        // Wait a bit for generation
        tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;

        let result = service.get_result(handle).unwrap();
        match result {
            ThumbnailResult::Ready(data) => {
                assert!(data.width <= 64);
                assert!(data.height <= 64);
            }
            _ => panic!("Expected Ready result"),
        }
    }
}
