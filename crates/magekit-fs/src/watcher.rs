//! File system watcher

use magekit_core::event::{FileChangeKind, FileSystemChanged};
use magekit_core::Result;
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher as NotifyWatcher};
use std::path::Path;
use std::sync::Arc;
use tracing::{debug, error, info};

/// File system watcher
pub struct FileWatcher {
    watcher: RecommendedWatcher,
}

impl FileWatcher {
    /// Create a new file watcher
    pub fn new<F>(callback: F) -> Result<Self>
    where
        F: Fn(FileSystemChanged) + Send + Sync + 'static,
    {
        let callback = Arc::new(callback);

        let watcher = notify::recommended_watcher(move |res: notify::Result<Event>| {
            match res {
                Ok(event) => {
                    let kind = match event.kind {
                        EventKind::Create(_) => FileChangeKind::Created,
                        EventKind::Modify(_) => FileChangeKind::Modified,
                        EventKind::Remove(_) => FileChangeKind::Deleted,
                        _ => return,
                    };

                    for path in event.paths {
                        debug!("File system event: {:?} {:?}", kind, path);
                        callback(FileSystemChanged { path, kind });
                    }
                }
                Err(e) => {
                    error!("Watch error: {}", e);
                }
            }
        })
        .map_err(|e| magekit_core::Error::Watch(e.to_string()))?;

        Ok(Self { watcher })
    }

    /// Watch a path
    pub fn watch(&mut self, path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref();
        info!("Watching path: {:?}", path);
        self.watcher
            .watch(path, RecursiveMode::NonRecursive)
            .map_err(|e| magekit_core::Error::Watch(e.to_string()))?;
        Ok(())
    }

    /// Unwatch a path
    pub fn unwatch(&mut self, path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref();
        info!("Unwatching path: {:?}", path);
        self.watcher
            .unwatch(path)
            .map_err(|e| magekit_core::Error::Watch(e.to_string()))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use tempfile::tempdir;

    #[test]
    fn test_file_watcher() {
        let dir = tempdir().unwrap();
        let counter = Arc::new(AtomicUsize::new(0));
        let counter_clone = counter.clone();

        let mut watcher = FileWatcher::new(move |_event| {
            counter_clone.fetch_add(1, Ordering::SeqCst);
        })
        .unwrap();

        watcher.watch(dir.path()).unwrap();

        // Create a file
        let file_path = dir.path().join("test.txt");
        std::fs::write(&file_path, "test").unwrap();

        // Wait a bit for the event
        std::thread::sleep(std::time::Duration::from_millis(100));

        assert!(counter.load(Ordering::SeqCst) > 0);
    }
}
