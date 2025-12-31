//! Application state

use magekit_core::{Config, SortState, ViewMode};
use magekit_fs::{FileOperation, OperationQueue};
use magekit_search::{FilterOptions, FileTypeFilter, ParsedFilter, matches_filter};
use magekit_thumbnail::ThumbnailService;
use std::path::PathBuf;
use std::sync::Arc;

/// Global application state
pub struct AppState {
    pub config: Config,
    pub operation_queue: Arc<OperationQueue>,
    pub thumbnail_service: Arc<ThumbnailService>,
}

impl AppState {
    pub fn new() -> Self {
        let config = Config::load().unwrap_or_default();
        let operation_queue = Arc::new(OperationQueue::new());
        let thumbnail_service = Arc::new(
            ThumbnailService::new(50).expect("Failed to create thumbnail service"),
        );

        // Start thumbnail processing
        let service = thumbnail_service.clone();
        tokio::spawn(async move {
            service.start_processing().await;
        });

        Self {
            config,
            operation_queue,
            thumbnail_service,
        }
    }
}

impl gpui::Global for AppState {}

/// Clipboard operation type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardOperation {
    Copy,
    Cut,
}

/// Clipboard content
#[derive(Debug, Clone)]
pub struct Clipboard {
    pub paths: Vec<PathBuf>,
    pub operation: ClipboardOperation,
}

/// Explorer state for a single pane
#[derive(Clone)]
pub struct ExplorerState {
    pub cwd: PathBuf,
    pub entries: Vec<magekit_core::FileEntry>,
    pub filtered_indices: Vec<usize>,
    pub sort: SortState,
    pub view_mode: ViewMode,
    pub selected_indices: Vec<usize>,
    pub show_hidden: bool,
    pub history: Vec<PathBuf>,
    pub history_index: usize,
    pub clipboard: Option<Clipboard>,
    pub operation_queue: Arc<OperationQueue>,
    /// Filter query for instant filtering
    pub filter_query: String,
    /// File type filter
    pub filter_type: Option<FileTypeFilter>,
}

impl ExplorerState {
    pub fn new(cwd: PathBuf) -> Self {
        let history = vec![cwd.clone()];
        Self {
            cwd,
            entries: Vec::new(),
            filtered_indices: Vec::new(),
            sort: SortState::default(),
            view_mode: ViewMode::List,
            selected_indices: Vec::new(),
            show_hidden: false,
            history,
            history_index: 0,
            clipboard: None,
            operation_queue: Arc::new(OperationQueue::new()),
            filter_query: String::new(),
            filter_type: None,
        }
    }

    pub fn with_queue(mut self, queue: Arc<OperationQueue>) -> Self {
        self.operation_queue = queue;
        self
    }

    pub fn load_directory(&mut self) {
        match magekit_fs::DirectoryListing::list_filtered(&self.cwd, &self.sort, self.show_hidden) {
            Ok(entries) => {
                self.entries = entries;
                self.apply_filter();
                self.selected_indices.clear();
            }
            Err(e) => {
                tracing::error!("Failed to load directory: {}", e);
            }
        }
    }

    /// Apply current filter to entries
    /// Supports special syntax: `type:dir`, `type:image`, `path:pattern`, etc.
    pub fn apply_filter(&mut self) {
        if self.filter_query.is_empty() && self.filter_type.is_none() {
            // No filter, show all entries
            self.filtered_indices = (0..self.entries.len()).collect();
        } else {
            // Parse the filter query for special syntax
            let parsed = ParsedFilter::parse(&self.filter_query);

            // Merge parsed filter with explicit type filter (explicit takes precedence)
            let options = FilterOptions {
                query: parsed.query,
                case_sensitive: false,
                file_type: self.filter_type.or(parsed.file_type),
                path_pattern: parsed.path_pattern,
            };

            self.filtered_indices = self
                .entries
                .iter()
                .enumerate()
                .filter(|(_, entry)| matches_filter(entry, &options))
                .map(|(i, _)| i)
                .collect();
        }
    }

    /// Set filter query and apply filter
    pub fn set_filter(&mut self, query: String) {
        self.filter_query = query;
        self.apply_filter();
        self.selected_indices.clear();
    }

    /// Set file type filter and apply filter
    pub fn set_type_filter(&mut self, filter_type: Option<FileTypeFilter>) {
        self.filter_type = filter_type;
        self.apply_filter();
        self.selected_indices.clear();
    }

    /// Clear all filters
    pub fn clear_filter(&mut self) {
        self.filter_query.clear();
        self.filter_type = None;
        self.apply_filter();
    }

    pub fn navigate_to(&mut self, path: PathBuf) {
        if path.is_dir() {
            // Truncate forward history
            self.history.truncate(self.history_index + 1);
            self.history.push(path.clone());
            self.history_index = self.history.len() - 1;

            self.cwd = path;
            // Clear filter when navigating
            self.filter_query.clear();
            self.filter_type = None;
            self.load_directory();
        }
    }

    pub fn go_back(&mut self) -> bool {
        if self.history_index > 0 {
            self.history_index -= 1;
            self.cwd = self.history[self.history_index].clone();
            self.load_directory();
            true
        } else {
            false
        }
    }

    pub fn go_forward(&mut self) -> bool {
        if self.history_index < self.history.len() - 1 {
            self.history_index += 1;
            self.cwd = self.history[self.history_index].clone();
            self.load_directory();
            true
        } else {
            false
        }
    }

    pub fn go_up(&mut self) -> bool {
        if let Some(parent) = self.cwd.parent() {
            self.navigate_to(parent.to_path_buf());
            true
        } else {
            false
        }
    }

    pub fn can_go_back(&self) -> bool {
        self.history_index > 0
    }

    pub fn can_go_forward(&self) -> bool {
        self.history_index < self.history.len() - 1
    }

    pub fn toggle_sort(&mut self, key: magekit_core::SortKey) {
        if self.sort.key == key {
            self.sort.direction = self.sort.direction.toggle();
        } else {
            self.sort.key = key;
            self.sort.direction = magekit_core::SortDirection::Ascending;
        }
        self.load_directory();
    }

    pub fn toggle_hidden(&mut self) {
        self.show_hidden = !self.show_hidden;
        self.load_directory();
    }

    pub fn select(&mut self, index: usize, extend: bool) {
        if extend {
            if let Some(pos) = self.selected_indices.iter().position(|&i| i == index) {
                self.selected_indices.remove(pos);
            } else {
                self.selected_indices.push(index);
            }
        } else {
            self.selected_indices = vec![index];
        }
    }

    pub fn select_all(&mut self) {
        self.selected_indices = (0..self.filtered_indices.len()).collect();
    }

    pub fn clear_selection(&mut self) {
        self.selected_indices.clear();
    }

    pub fn is_selected(&self, index: usize) -> bool {
        self.selected_indices.contains(&index)
    }

    pub fn get_entry(&self, index: usize) -> Option<&magekit_core::FileEntry> {
        self.filtered_indices
            .get(index)
            .and_then(|&i| self.entries.get(i))
    }

    pub fn visible_count(&self) -> usize {
        self.filtered_indices.len()
    }

    /// Get selected file paths
    pub fn selected_paths(&self) -> Vec<PathBuf> {
        self.selected_indices
            .iter()
            .filter_map(|&i| self.get_entry(i).map(|e| e.path.clone()))
            .collect()
    }

    /// Copy selected files to clipboard
    pub fn copy_selected(&mut self) {
        let paths = self.selected_paths();
        if !paths.is_empty() {
            self.clipboard = Some(Clipboard {
                paths,
                operation: ClipboardOperation::Copy,
            });
        }
    }

    /// Cut selected files to clipboard
    pub fn cut_selected(&mut self) {
        let paths = self.selected_paths();
        if !paths.is_empty() {
            self.clipboard = Some(Clipboard {
                paths,
                operation: ClipboardOperation::Cut,
            });
        }
    }

    /// Paste files from clipboard to current directory
    pub fn paste(&mut self) -> Option<u64> {
        let clipboard = self.clipboard.take()?;
        let dest_dir = self.cwd.clone();

        let items: Vec<_> = clipboard
            .paths
            .iter()
            .map(|p| {
                let name = p.file_name().unwrap_or_default();
                let dest = dest_dir.join(name);
                (p.clone(), dest)
            })
            .collect();

        let operation = match clipboard.operation {
            ClipboardOperation::Copy => FileOperation::BatchCopy { items },
            ClipboardOperation::Cut => FileOperation::BatchMove { items },
        };

        let id = self.operation_queue.queue(operation);

        // If it was a cut operation, don't restore clipboard
        // If it was a copy operation, restore clipboard for potential re-paste
        if clipboard.operation == ClipboardOperation::Copy {
            self.clipboard = Some(clipboard);
        }

        Some(id)
    }

    /// Delete selected files (move to trash)
    pub fn trash_selected(&mut self) -> Option<u64> {
        let paths = self.selected_paths();
        if paths.is_empty() {
            return None;
        }

        let operation = FileOperation::BatchTrash { paths };
        let id = self.operation_queue.queue(operation);
        self.clear_selection();
        Some(id)
    }

    /// Permanently delete selected files
    pub fn delete_selected(&mut self) -> Option<u64> {
        let paths = self.selected_paths();
        if paths.is_empty() {
            return None;
        }

        let operation = FileOperation::BatchDelete { paths };
        let id = self.operation_queue.queue(operation);
        self.clear_selection();
        Some(id)
    }

    /// Create a new folder in current directory
    pub fn create_folder(&mut self, name: &str) -> Option<u64> {
        let path = self.cwd.join(name);
        let operation = FileOperation::CreateDir { path };
        Some(self.operation_queue.queue(operation))
    }

    /// Create a new file in current directory
    pub fn create_file(&mut self, name: &str) -> Option<u64> {
        let path = self.cwd.join(name);
        let operation = FileOperation::CreateFile { path };
        Some(self.operation_queue.queue(operation))
    }

    /// Rename a file
    pub fn rename(&mut self, from: PathBuf, new_name: &str) -> Option<u64> {
        let to = from.parent()?.join(new_name);
        let operation = FileOperation::Rename { from, to };
        Some(self.operation_queue.queue(operation))
    }

    /// Check if clipboard has content
    pub fn has_clipboard(&self) -> bool {
        self.clipboard.is_some()
    }

    /// Check if clipboard operation is cut
    pub fn is_cut_operation(&self) -> bool {
        self.clipboard
            .as_ref()
            .map(|c| c.operation == ClipboardOperation::Cut)
            .unwrap_or(false)
    }
}
