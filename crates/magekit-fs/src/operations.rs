//! File operations (copy, move, delete, etc.)

use async_channel::{Receiver, Sender};
use magekit_core::{
    event::{global_event_bus, OperationCompleted, OperationProgress},
    Result,
};
use parking_lot::Mutex;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tracing::{debug, info, instrument};

/// Buffer size for file copy operations (1MB)
const COPY_BUFFER_SIZE: usize = 1024 * 1024;

/// File operation types
#[derive(Debug, Clone)]
pub enum FileOperation {
    Copy {
        from: PathBuf,
        to: PathBuf,
    },
    Move {
        from: PathBuf,
        to: PathBuf,
    },
    Delete {
        path: PathBuf,
    },
    Trash {
        path: PathBuf,
    },
    CreateDir {
        path: PathBuf,
    },
    CreateFile {
        path: PathBuf,
    },
    Rename {
        from: PathBuf,
        to: PathBuf,
    },
    /// Batch copy multiple files
    BatchCopy {
        items: Vec<(PathBuf, PathBuf)>,
    },
    /// Batch move multiple files
    BatchMove {
        items: Vec<(PathBuf, PathBuf)>,
    },
    /// Batch delete multiple files
    BatchDelete {
        paths: Vec<PathBuf>,
    },
    /// Batch trash multiple files
    BatchTrash {
        paths: Vec<PathBuf>,
    },
}

impl FileOperation {
    /// Get a human-readable description of the operation
    pub fn description(&self) -> String {
        match self {
            FileOperation::Copy { from, .. } => {
                format!("Copy {}", from.file_name().unwrap_or_default().to_string_lossy())
            }
            FileOperation::Move { from, .. } => {
                format!("Move {}", from.file_name().unwrap_or_default().to_string_lossy())
            }
            FileOperation::Delete { path } => {
                format!("Delete {}", path.file_name().unwrap_or_default().to_string_lossy())
            }
            FileOperation::Trash { path } => {
                format!("Trash {}", path.file_name().unwrap_or_default().to_string_lossy())
            }
            FileOperation::CreateDir { path } => {
                format!("Create folder {}", path.file_name().unwrap_or_default().to_string_lossy())
            }
            FileOperation::CreateFile { path } => {
                format!("Create file {}", path.file_name().unwrap_or_default().to_string_lossy())
            }
            FileOperation::Rename { from, to } => {
                format!(
                    "Rename {} → {}",
                    from.file_name().unwrap_or_default().to_string_lossy(),
                    to.file_name().unwrap_or_default().to_string_lossy()
                )
            }
            FileOperation::BatchCopy { items } => format!("Copy {} items", items.len()),
            FileOperation::BatchMove { items } => format!("Move {} items", items.len()),
            FileOperation::BatchDelete { paths } => format!("Delete {} items", paths.len()),
            FileOperation::BatchTrash { paths } => format!("Trash {} items", paths.len()),
        }
    }
}

/// Conflict resolution strategy
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConflictResolution {
    /// Skip the file
    Skip,
    /// Overwrite the existing file
    Overwrite,
    /// Rename the new file (add suffix)
    #[default]
    Rename,
    /// Ask user (not implemented yet, falls back to Rename)
    Ask,
}

/// Operation status
#[derive(Debug, Clone)]
pub struct OperationStatus {
    pub id: u64,
    pub operation: FileOperation,
    pub progress: f32,
    pub state: OperationState,
    pub message: String,
    pub bytes_processed: u64,
    pub bytes_total: u64,
    pub items_processed: usize,
    pub items_total: usize,
}

impl OperationStatus {
    fn new(id: u64, operation: FileOperation) -> Self {
        let items_total = match &operation {
            FileOperation::BatchCopy { items } => items.len(),
            FileOperation::BatchMove { items } => items.len(),
            FileOperation::BatchDelete { paths } => paths.len(),
            FileOperation::BatchTrash { paths } => paths.len(),
            _ => 1,
        };

        Self {
            id,
            operation,
            progress: 0.0,
            state: OperationState::Pending,
            message: "Queued".to_string(),
            bytes_processed: 0,
            bytes_total: 0,
            items_processed: 0,
            items_total,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationState {
    Pending,
    Running,
    Completed,
    Failed,
    Cancelled,
}

/// Progress callback type
pub type ProgressCallback = Arc<dyn Fn(u64, f32, &str) + Send + Sync>;

/// Operation queue for managing file operations
pub struct OperationQueue {
    next_id: Arc<Mutex<u64>>,
    operations: Arc<Mutex<HashMap<u64, OperationStatus>>>,
    tx: Sender<(u64, FileOperation, ConflictResolution)>,
    rx: Receiver<(u64, FileOperation, ConflictResolution)>,
    conflict_resolution: Arc<Mutex<ConflictResolution>>,
}

impl OperationQueue {
    pub fn new() -> Self {
        let (tx, rx) = async_channel::unbounded();

        Self {
            next_id: Arc::new(Mutex::new(0)),
            operations: Arc::new(Mutex::new(HashMap::new())),
            tx,
            rx,
            conflict_resolution: Arc::new(Mutex::new(ConflictResolution::default())),
        }
    }

    /// Set default conflict resolution strategy
    pub fn set_conflict_resolution(&self, resolution: ConflictResolution) {
        *self.conflict_resolution.lock() = resolution;
    }

    /// Queue a new operation
    pub fn queue(&self, operation: FileOperation) -> u64 {
        let resolution = *self.conflict_resolution.lock();
        self.queue_with_resolution(operation, resolution)
    }

    /// Queue a new operation with specific conflict resolution
    pub fn queue_with_resolution(
        &self,
        operation: FileOperation,
        resolution: ConflictResolution,
    ) -> u64 {
        let id = {
            let mut next_id = self.next_id.lock();
            let id = *next_id;
            *next_id += 1;
            id
        };

        let status = OperationStatus::new(id, operation.clone());
        self.operations.lock().insert(id, status);
        let _ = self.tx.try_send((id, operation, resolution));

        info!("Queued operation {}", id);
        id
    }

    /// Get operation status
    pub fn get_status(&self, id: u64) -> Option<OperationStatus> {
        self.operations.lock().get(&id).cloned()
    }

    /// Get all operations
    pub fn get_all(&self) -> Vec<OperationStatus> {
        self.operations.lock().values().cloned().collect()
    }

    /// Get active operations (pending or running)
    pub fn get_active(&self) -> Vec<OperationStatus> {
        self.operations
            .lock()
            .values()
            .filter(|s| s.state == OperationState::Pending || s.state == OperationState::Running)
            .cloned()
            .collect()
    }

    /// Get completed operations
    pub fn get_completed(&self) -> Vec<OperationStatus> {
        self.operations
            .lock()
            .values()
            .filter(|s| {
                s.state == OperationState::Completed
                    || s.state == OperationState::Failed
                    || s.state == OperationState::Cancelled
            })
            .cloned()
            .collect()
    }

    /// Clear completed operations from history
    pub fn clear_completed(&self) {
        let mut ops = self.operations.lock();
        ops.retain(|_, s| {
            s.state == OperationState::Pending || s.state == OperationState::Running
        });
    }

    /// Cancel an operation
    pub fn cancel(&self, id: u64) -> bool {
        if let Some(status) = self.operations.lock().get_mut(&id) {
            if status.state == OperationState::Pending || status.state == OperationState::Running {
                status.state = OperationState::Cancelled;
                status.message = "Cancelled".to_string();
                return true;
            }
        }
        false
    }

    /// Check if an operation is cancelled
    fn is_cancelled(&self, id: u64) -> bool {
        self.operations
            .lock()
            .get(&id)
            .map(|s| s.state == OperationState::Cancelled)
            .unwrap_or(false)
    }

    /// Update operation progress
    fn update_progress(&self, id: u64, progress: f32, message: &str) {
        if let Some(status) = self.operations.lock().get_mut(&id) {
            status.progress = progress;
            status.message = message.to_string();
        }

        // Emit progress event
        global_event_bus().emit(OperationProgress {
            operation_id: id,
            progress,
            message: message.to_string(),
        });
    }

    /// Update operation bytes progress
    fn update_bytes_progress(&self, id: u64, bytes_processed: u64, bytes_total: u64) {
        if let Some(status) = self.operations.lock().get_mut(&id) {
            status.bytes_processed = bytes_processed;
            status.bytes_total = bytes_total;
            if bytes_total > 0 {
                status.progress = bytes_processed as f32 / bytes_total as f32;
            }
        }
    }

    /// Update operation items progress
    fn update_items_progress(&self, id: u64, items_processed: usize, items_total: usize) {
        if let Some(status) = self.operations.lock().get_mut(&id) {
            status.items_processed = items_processed;
            status.items_total = items_total;
            if items_total > 0 {
                status.progress = items_processed as f32 / items_total as f32;
            }
        }
    }

    /// Start processing operations
    pub async fn start_processing(&self) {
        let rx = self.rx.clone();
        let operations = self.operations.clone();
        let queue = OperationQueueHandle {
            operations: operations.clone(),
        };

        tokio::spawn(async move {
            while let Ok((id, operation, resolution)) = rx.recv().await {
                // Update status to running
                {
                    if let Some(status) = operations.lock().get_mut(&id) {
                        if status.state == OperationState::Cancelled {
                            continue;
                        }
                        status.state = OperationState::Running;
                        status.message = "Processing...".to_string();
                    }
                }

                // Execute operation
                let result = Self::execute_operation(id, &operation, resolution, &queue).await;

                // Update final status
                let (success, message) = {
                    if let Some(status) = operations.lock().get_mut(&id) {
                        match result {
                            Ok(_) => {
                                status.state = OperationState::Completed;
                                status.progress = 1.0;
                                status.message = "Completed".to_string();
                                (true, "Completed".to_string())
                            }
                            Err(e) => {
                                status.state = OperationState::Failed;
                                let msg = format!("Failed: {}", e);
                                status.message = msg.clone();
                                (false, msg)
                            }
                        }
                    } else {
                        (false, "Unknown error".to_string())
                    }
                };

                // Emit completion event
                global_event_bus().emit(OperationCompleted {
                    operation_id: id,
                    success,
                    message,
                });
            }
        });
    }

    #[instrument(skip_all)]
    async fn execute_operation(
        id: u64,
        operation: &FileOperation,
        resolution: ConflictResolution,
        queue: &OperationQueueHandle,
    ) -> Result<()> {
        match operation {
            FileOperation::Copy { from, to } => {
                let to = resolve_conflict(to, resolution)?;
                copy_file_with_progress(from, &to, id, queue).await?;
            }
            FileOperation::Move { from, to } => {
                let to = resolve_conflict(to, resolution)?;
                debug!("Moving {:?} to {:?}", from, to);
                // Try rename first (fast path for same filesystem)
                if tokio::fs::rename(from, &to).await.is_err() {
                    // Fall back to copy + delete
                    copy_file_with_progress(from, &to, id, queue).await?;
                    if from.is_dir() {
                        tokio::fs::remove_dir_all(from).await?;
                    } else {
                        tokio::fs::remove_file(from).await?;
                    }
                }
            }
            FileOperation::Delete { path } => {
                debug!("Deleting {:?}", path);
                if path.is_dir() {
                    tokio::fs::remove_dir_all(path).await?;
                } else {
                    tokio::fs::remove_file(path).await?;
                }
            }
            FileOperation::Trash { path } => {
                debug!("Moving to trash: {:?}", path);
                trash::delete(path)
                    .map_err(|e| magekit_core::Error::Internal(format!("Failed to trash: {}", e)))?;
            }
            FileOperation::CreateDir { path } => {
                debug!("Creating directory {:?}", path);
                tokio::fs::create_dir_all(path).await?;
            }
            FileOperation::CreateFile { path } => {
                debug!("Creating file {:?}", path);
                tokio::fs::File::create(path).await?;
            }
            FileOperation::Rename { from, to } => {
                let to = resolve_conflict(to, resolution)?;
                debug!("Renaming {:?} to {:?}", from, to);
                tokio::fs::rename(from, &to).await?;
            }
            FileOperation::BatchCopy { items } => {
                let total = items.len();
                for (i, (from, to)) in items.iter().enumerate() {
                    if queue.is_cancelled(id) {
                        return Err(magekit_core::Error::Internal("Cancelled".to_string()));
                    }
                    let to = resolve_conflict(to, resolution)?;
                    queue.update_items_progress(id, i, total);
                    queue.update_progress(
                        id,
                        i as f32 / total as f32,
                        &format!(
                            "Copying {} ({}/{})",
                            from.file_name().unwrap_or_default().to_string_lossy(),
                            i + 1,
                            total
                        ),
                    );
                    copy_file_with_progress(from, &to, id, queue).await?;
                }
                queue.update_items_progress(id, total, total);
            }
            FileOperation::BatchMove { items } => {
                let total = items.len();
                for (i, (from, to)) in items.iter().enumerate() {
                    if queue.is_cancelled(id) {
                        return Err(magekit_core::Error::Internal("Cancelled".to_string()));
                    }
                    let to = resolve_conflict(to, resolution)?;
                    queue.update_items_progress(id, i, total);
                    queue.update_progress(
                        id,
                        i as f32 / total as f32,
                        &format!(
                            "Moving {} ({}/{})",
                            from.file_name().unwrap_or_default().to_string_lossy(),
                            i + 1,
                            total
                        ),
                    );
                    // Try rename first
                    if tokio::fs::rename(from, &to).await.is_err() {
                        copy_file_with_progress(from, &to, id, queue).await?;
                        if from.is_dir() {
                            tokio::fs::remove_dir_all(from).await?;
                        } else {
                            tokio::fs::remove_file(from).await?;
                        }
                    }
                }
                queue.update_items_progress(id, total, total);
            }
            FileOperation::BatchDelete { paths } => {
                let total = paths.len();
                for (i, path) in paths.iter().enumerate() {
                    if queue.is_cancelled(id) {
                        return Err(magekit_core::Error::Internal("Cancelled".to_string()));
                    }
                    queue.update_items_progress(id, i, total);
                    queue.update_progress(
                        id,
                        i as f32 / total as f32,
                        &format!(
                            "Deleting {} ({}/{})",
                            path.file_name().unwrap_or_default().to_string_lossy(),
                            i + 1,
                            total
                        ),
                    );
                    if path.is_dir() {
                        tokio::fs::remove_dir_all(path).await?;
                    } else {
                        tokio::fs::remove_file(path).await?;
                    }
                }
                queue.update_items_progress(id, total, total);
            }
            FileOperation::BatchTrash { paths } => {
                let total = paths.len();
                for (i, path) in paths.iter().enumerate() {
                    if queue.is_cancelled(id) {
                        return Err(magekit_core::Error::Internal("Cancelled".to_string()));
                    }
                    queue.update_items_progress(id, i, total);
                    queue.update_progress(
                        id,
                        i as f32 / total as f32,
                        &format!(
                            "Trashing {} ({}/{})",
                            path.file_name().unwrap_or_default().to_string_lossy(),
                            i + 1,
                            total
                        ),
                    );
                    trash::delete(path).map_err(|e| {
                        magekit_core::Error::Internal(format!("Failed to trash: {}", e))
                    })?;
                }
                queue.update_items_progress(id, total, total);
            }
        }

        Ok(())
    }
}

impl Default for OperationQueue {
    fn default() -> Self {
        Self::new()
    }
}

/// Handle for updating operation progress from within async tasks
struct OperationQueueHandle {
    operations: Arc<Mutex<HashMap<u64, OperationStatus>>>,
}

impl OperationQueueHandle {
    fn update_progress(&self, id: u64, progress: f32, message: &str) {
        if let Some(status) = self.operations.lock().get_mut(&id) {
            status.progress = progress;
            status.message = message.to_string();
        }
        global_event_bus().emit(OperationProgress {
            operation_id: id,
            progress,
            message: message.to_string(),
        });
    }

    fn update_bytes_progress(&self, id: u64, bytes_processed: u64, bytes_total: u64) {
        if let Some(status) = self.operations.lock().get_mut(&id) {
            status.bytes_processed = bytes_processed;
            status.bytes_total = bytes_total;
            if bytes_total > 0 {
                status.progress = bytes_processed as f32 / bytes_total as f32;
            }
        }
    }

    fn update_items_progress(&self, id: u64, items_processed: usize, items_total: usize) {
        if let Some(status) = self.operations.lock().get_mut(&id) {
            status.items_processed = items_processed;
            status.items_total = items_total;
        }
    }

    fn is_cancelled(&self, id: u64) -> bool {
        self.operations
            .lock()
            .get(&id)
            .map(|s| s.state == OperationState::Cancelled)
            .unwrap_or(false)
    }
}

/// Resolve file conflict based on strategy
fn resolve_conflict(path: &PathBuf, resolution: ConflictResolution) -> Result<PathBuf> {
    if !path.exists() {
        return Ok(path.clone());
    }

    match resolution {
        ConflictResolution::Skip => {
            Err(magekit_core::Error::Internal("File exists, skipping".to_string()))
        }
        ConflictResolution::Overwrite => Ok(path.clone()),
        ConflictResolution::Rename | ConflictResolution::Ask => {
            // Generate unique name
            let stem = path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            let ext = path
                .extension()
                .map(|e| format!(".{}", e.to_string_lossy()))
                .unwrap_or_default();
            let parent = path.parent().unwrap_or(path);

            let mut counter = 1;
            loop {
                let new_name = format!("{} ({}){}", stem, counter, ext);
                let new_path = parent.join(&new_name);
                if !new_path.exists() {
                    return Ok(new_path);
                }
                counter += 1;
                if counter > 1000 {
                    return Err(magekit_core::Error::Internal(
                        "Could not generate unique filename".to_string(),
                    ));
                }
            }
        }
    }
}

/// Copy a file with progress tracking
async fn copy_file_with_progress(
    from: &PathBuf,
    to: &PathBuf,
    id: u64,
    queue: &OperationQueueHandle,
) -> Result<()> {
    if from.is_dir() {
        copy_dir_with_progress(from, to, id, queue).await
    } else {
        copy_single_file_with_progress(from, to, id, queue).await
    }
}

/// Copy a single file with progress tracking
async fn copy_single_file_with_progress(
    from: &PathBuf,
    to: &PathBuf,
    id: u64,
    queue: &OperationQueueHandle,
) -> Result<()> {
    debug!("Copying file {:?} to {:?}", from, to);

    // Ensure parent directory exists
    if let Some(parent) = to.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }

    let metadata = tokio::fs::metadata(from).await?;
    let total_size = metadata.len();

    // For small files, use simple copy
    if total_size < COPY_BUFFER_SIZE as u64 * 2 {
        tokio::fs::copy(from, to).await?;
        queue.update_bytes_progress(id, total_size, total_size);
        return Ok(());
    }

    // For large files, copy with progress
    let mut src = tokio::fs::File::open(from).await?;
    let mut dst = tokio::fs::File::create(to).await?;
    let mut buffer = vec![0u8; COPY_BUFFER_SIZE];
    let mut bytes_copied: u64 = 0;

    loop {
        if queue.is_cancelled(id) {
            // Clean up partial file
            let _ = tokio::fs::remove_file(to).await;
            return Err(magekit_core::Error::Internal("Cancelled".to_string()));
        }

        let bytes_read = src.read(&mut buffer).await?;
        if bytes_read == 0 {
            break;
        }

        dst.write_all(&buffer[..bytes_read]).await?;
        bytes_copied += bytes_read as u64;

        queue.update_bytes_progress(id, bytes_copied, total_size);
        queue.update_progress(
            id,
            bytes_copied as f32 / total_size as f32,
            &format!(
                "Copying {} ({}/{})",
                from.file_name().unwrap_or_default().to_string_lossy(),
                format_bytes(bytes_copied),
                format_bytes(total_size)
            ),
        );
    }

    dst.flush().await?;

    // Copy permissions
    #[cfg(unix)]
    {
        let perms = metadata.permissions();
        tokio::fs::set_permissions(to, perms).await?;
    }

    Ok(())
}

/// Copy a directory recursively with progress tracking
async fn copy_dir_with_progress(
    from: &PathBuf,
    to: &PathBuf,
    id: u64,
    queue: &OperationQueueHandle,
) -> Result<()> {
    debug!("Copying directory {:?} to {:?}", from, to);

    tokio::fs::create_dir_all(to).await?;

    let mut entries = tokio::fs::read_dir(from).await?;
    while let Some(entry) = entries.next_entry().await? {
        if queue.is_cancelled(id) {
            return Err(magekit_core::Error::Internal("Cancelled".to_string()));
        }

        let src_path = entry.path();
        let dst_path = to.join(entry.file_name());

        if src_path.is_dir() {
            Box::pin(copy_dir_with_progress(&src_path, &dst_path, id, queue)).await?;
        } else {
            copy_single_file_with_progress(&src_path, &dst_path, id, queue).await?;
        }
    }

    Ok(())
}

/// Format bytes as human-readable string
fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.1} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_operation_queue() {
        let queue = OperationQueue::new();
        queue.start_processing().await;

        let dir = tempdir().unwrap();
        let from = dir.path().join("test.txt");
        let to = dir.path().join("test_copy.txt");

        std::fs::write(&from, "test").unwrap();

        let id = queue.queue(FileOperation::Copy {
            from: from.clone(),
            to: to.clone(),
        });

        // Wait a bit for operation to complete
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

        let status = queue.get_status(id).unwrap();
        assert_eq!(status.state, OperationState::Completed);
        assert!(to.exists());
    }

    #[tokio::test]
    async fn test_conflict_resolution_rename() {
        let dir = tempdir().unwrap();
        let existing = dir.path().join("test.txt");
        std::fs::write(&existing, "existing").unwrap();

        let resolved = resolve_conflict(&existing, ConflictResolution::Rename).unwrap();
        assert_eq!(resolved, dir.path().join("test (1).txt"));
    }

    #[tokio::test]
    async fn test_batch_operations() {
        let queue = OperationQueue::new();
        queue.start_processing().await;

        let dir = tempdir().unwrap();
        let src_dir = dir.path().join("src");
        let dst_dir = dir.path().join("dst");
        std::fs::create_dir_all(&src_dir).unwrap();
        std::fs::create_dir_all(&dst_dir).unwrap();

        // Create test files
        let items: Vec<_> = (0..5)
            .map(|i| {
                let from = src_dir.join(format!("file{}.txt", i));
                let to = dst_dir.join(format!("file{}.txt", i));
                std::fs::write(&from, format!("content {}", i)).unwrap();
                (from, to)
            })
            .collect();

        let id = queue.queue(FileOperation::BatchCopy { items: items.clone() });

        // Wait for completion
        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

        let status = queue.get_status(id).unwrap();
        assert_eq!(status.state, OperationState::Completed);

        // Verify all files were copied
        for (_, to) in items {
            assert!(to.exists());
        }
    }
}
