//! Index service with file system watcher integration
//!
//! This module provides:
//! - Automatic index updates via file system watcher
//! - Index root management (add/remove directories)
//! - Background indexing with progress reporting

use crate::{FileIndexer, IndexConfig, IndexError, IndexStats, SearchHit};
use magekit_core::event::FileSystemChanged;
use magekit_fs::FileWatcher;
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::{debug, error, info, warn};

/// Index service configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexServiceConfig {
    /// Directory to store the index
    pub index_dir: PathBuf,
    /// Indexed root directories
    pub roots: Vec<PathBuf>,
    /// Memory budget for indexing (in bytes)
    pub memory_budget: usize,
    /// Whether indexing is enabled
    pub enabled: bool,
}

impl Default for IndexServiceConfig {
    fn default() -> Self {
        let index_dir = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("magekit")
            .join("index");

        Self {
            index_dir,
            roots: Vec::new(),
            memory_budget: 50_000_000, // 50MB
            enabled: false,            // Disabled by default
        }
    }
}

/// Index service state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexState {
    /// Index is disabled
    Disabled,
    /// Index is idle (ready for queries)
    Idle,
    /// Index is building
    Building,
    /// Index encountered an error
    Error,
}

/// Index service event
#[derive(Debug, Clone)]
pub enum IndexEvent {
    /// Index state changed
    StateChanged(IndexState),
    /// Index progress update
    Progress { current: usize, total: usize },
    /// Index completed
    Completed(IndexStats),
    /// Index error
    Error(String),
}

/// Index service for managing file indexing
pub struct IndexService {
    indexer: Option<FileIndexer>,
    config: Arc<RwLock<IndexServiceConfig>>,
    state: Arc<RwLock<IndexState>>,
    watcher: Option<FileWatcher>,
    event_tx: Option<mpsc::UnboundedSender<IndexEvent>>,
    pending_updates: Arc<RwLock<HashSet<PathBuf>>>,
}

impl IndexService {
    /// Create a new index service
    pub fn new(config: IndexServiceConfig) -> Result<Self, IndexError> {
        let state = if config.enabled {
            IndexState::Idle
        } else {
            IndexState::Disabled
        };

        let indexer = if config.enabled {
            let index_config = IndexConfig {
                index_dir: config.index_dir.clone(),
                roots: config.roots.clone(),
                memory_budget: config.memory_budget,
            };
            Some(FileIndexer::new(index_config)?)
        } else {
            None
        };

        Ok(Self {
            indexer,
            config: Arc::new(RwLock::new(config)),
            state: Arc::new(RwLock::new(state)),
            watcher: None,
            event_tx: None,
            pending_updates: Arc::new(RwLock::new(HashSet::new())),
        })
    }

    /// Subscribe to index events
    pub fn subscribe(&mut self) -> mpsc::UnboundedReceiver<IndexEvent> {
        let (tx, rx) = mpsc::unbounded_channel();
        self.event_tx = Some(tx);
        rx
    }

    /// Get current index state
    pub fn state(&self) -> IndexState {
        *self.state.read()
    }

    /// Enable indexing
    pub fn enable(&mut self) -> Result<(), IndexError> {
        let config = self.config.read().clone();

        if self.indexer.is_none() {
            let index_config = IndexConfig {
                index_dir: config.index_dir.clone(),
                roots: config.roots.clone(),
                memory_budget: config.memory_budget,
            };
            self.indexer = Some(FileIndexer::new(index_config)?);
        }

        {
            let mut config = self.config.write();
            config.enabled = true;
        }

        self.set_state(IndexState::Idle);
        info!("Index service enabled");
        Ok(())
    }

    /// Disable indexing
    pub fn disable(&mut self) {
        self.indexer = None;
        self.stop_watching();

        {
            let mut config = self.config.write();
            config.enabled = false;
        }

        self.set_state(IndexState::Disabled);
        info!("Index service disabled");
    }

    /// Add a root directory to index
    pub fn add_root(&mut self, path: PathBuf) {
        let mut config = self.config.write();
        if !config.roots.contains(&path) {
            config.roots.push(path.clone());
            info!("Added index root: {:?}", path);
        }
    }

    /// Remove a root directory from index
    pub fn remove_root(&mut self, path: &Path) {
        let mut config = self.config.write();
        config.roots.retain(|p| p != path);
        info!("Removed index root: {:?}", path);
    }

    /// Get indexed roots
    pub fn roots(&self) -> Vec<PathBuf> {
        self.config.read().roots.clone()
    }

    /// Start watching for file system changes
    pub fn start_watching(&mut self) -> Result<(), IndexError> {
        let pending_updates = self.pending_updates.clone();

        let watcher = FileWatcher::new(move |event: FileSystemChanged| {
            debug!("File change detected: {:?} {:?}", event.kind, event.path);
            let mut updates = pending_updates.write();
            updates.insert(event.path);
        })
        .map_err(|e| IndexError::Io(std::io::Error::new(std::io::ErrorKind::Other, e.to_string())))?;

        self.watcher = Some(watcher);

        // Watch all roots
        let roots = self.roots();
        if let Some(ref mut watcher) = self.watcher {
            for root in roots {
                if let Err(e) = watcher.watch(&root) {
                    warn!("Failed to watch {:?}: {}", root, e);
                }
            }
        }

        info!("Started file system watching");
        Ok(())
    }

    /// Stop watching for file system changes
    pub fn stop_watching(&mut self) {
        self.watcher = None;
        info!("Stopped file system watching");
    }

    /// Build full index
    pub async fn build_full_index(&mut self) -> Result<IndexStats, IndexError> {
        let indexer = self
            .indexer
            .as_ref()
            .ok_or_else(|| IndexError::Io(std::io::Error::new(
                std::io::ErrorKind::Other,
                "Index service is disabled",
            )))?;

        let roots = self.roots();

        self.set_state(IndexState::Building);
        self.emit_event(IndexEvent::StateChanged(IndexState::Building));

        match indexer.build_index_for_roots(&roots).await {
            Ok(stats) => {
                self.set_state(IndexState::Idle);
                self.emit_event(IndexEvent::Completed(stats.clone()));
                self.emit_event(IndexEvent::StateChanged(IndexState::Idle));
                info!("Full index build completed: {} files indexed", stats.files_indexed);
                Ok(stats)
            }
            Err(e) => {
                self.set_state(IndexState::Error);
                self.emit_event(IndexEvent::Error(e.to_string()));
                self.emit_event(IndexEvent::StateChanged(IndexState::Error));
                error!("Full index build failed: {}", e);
                Err(e)
            }
        }
    }

    /// Process pending file system updates
    pub async fn process_pending_updates(&self) -> Result<usize, IndexError> {
        let indexer = self
            .indexer
            .as_ref()
            .ok_or_else(|| IndexError::Io(std::io::Error::new(
                std::io::ErrorKind::Other,
                "Index service is disabled",
            )))?;

        let updates: Vec<PathBuf> = {
            let mut pending = self.pending_updates.write();
            pending.drain().collect()
        };

        let count = updates.len();
        if count == 0 {
            return Ok(0);
        }

        debug!("Processing {} pending updates", count);

        for path in updates {
            if path.exists() {
                if let Err(e) = indexer.update_file(&path).await {
                    warn!("Failed to update index for {:?}: {}", path, e);
                }
            } else {
                if let Err(e) = indexer.remove_file(&path).await {
                    warn!("Failed to remove {:?} from index: {}", path, e);
                }
            }
        }

        Ok(count)
    }

    /// Search the index
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<SearchHit>, IndexError> {
        let indexer = self
            .indexer
            .as_ref()
            .ok_or_else(|| IndexError::Io(std::io::Error::new(
                std::io::ErrorKind::Other,
                "Index service is disabled",
            )))?;

        indexer.search(query, limit)
    }

    /// Get index statistics
    pub fn stats(&self) -> Option<IndexStats> {
        self.indexer.as_ref().map(|i| i.stats())
    }

    /// Clear the index
    pub async fn clear(&self) -> Result<(), IndexError> {
        let indexer = self
            .indexer
            .as_ref()
            .ok_or_else(|| IndexError::Io(std::io::Error::new(
                std::io::ErrorKind::Other,
                "Index service is disabled",
            )))?;

        indexer.clear().await?;
        info!("Index cleared");
        Ok(())
    }

    /// Get current configuration
    pub fn config(&self) -> IndexServiceConfig {
        self.config.read().clone()
    }

    fn set_state(&self, state: IndexState) {
        *self.state.write() = state;
    }

    fn emit_event(&self, event: IndexEvent) {
        if let Some(ref tx) = self.event_tx {
            let _ = tx.send(event);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_index_service_disabled_by_default() {
        let config = IndexServiceConfig::default();
        assert!(!config.enabled);

        let service = IndexService::new(config).unwrap();
        assert_eq!(service.state(), IndexState::Disabled);
    }

    #[tokio::test]
    async fn test_index_service_enable_disable() {
        let temp_dir = TempDir::new().unwrap();
        let config = IndexServiceConfig {
            index_dir: temp_dir.path().to_path_buf(),
            roots: vec![],
            memory_budget: 15_000_000,
            enabled: false,
        };

        let mut service = IndexService::new(config).unwrap();
        assert_eq!(service.state(), IndexState::Disabled);

        service.enable().unwrap();
        assert_eq!(service.state(), IndexState::Idle);

        service.disable();
        assert_eq!(service.state(), IndexState::Disabled);
    }

    #[tokio::test]
    async fn test_index_service_add_remove_root() {
        let temp_dir = TempDir::new().unwrap();
        let test_dir = TempDir::new().unwrap();

        let config = IndexServiceConfig {
            index_dir: temp_dir.path().to_path_buf(),
            roots: vec![],
            memory_budget: 15_000_000,
            enabled: true,
        };

        let mut service = IndexService::new(config).unwrap();

        // Add root
        service.add_root(test_dir.path().to_path_buf());
        assert_eq!(service.roots().len(), 1);

        // Remove root
        service.remove_root(test_dir.path());
        assert_eq!(service.roots().len(), 0);
    }

    #[tokio::test]
    async fn test_index_service_build_and_search() {
        let temp_dir = TempDir::new().unwrap();
        let test_dir = TempDir::new().unwrap();

        // Create test files
        std::fs::write(test_dir.path().join("hello.txt"), "Hello World").unwrap();
        std::fs::write(test_dir.path().join("world.txt"), "World").unwrap();

        let config = IndexServiceConfig {
            index_dir: temp_dir.path().to_path_buf(),
            roots: vec![test_dir.path().to_path_buf()],
            memory_budget: 15_000_000,
            enabled: true,
        };

        let mut service = IndexService::new(config).unwrap();
        let stats = service.build_full_index().await.unwrap();

        assert!(stats.files_indexed >= 2);

        // Search
        let results = service.search("hello", 10).unwrap();
        assert!(!results.is_empty());
    }
}
