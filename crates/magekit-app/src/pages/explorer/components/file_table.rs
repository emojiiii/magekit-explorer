//! File table component using gpui-component Table
//!
//! Displays files in a table format with columns for name, type, size, and modified date.

use gpui::prelude::*;
use gpui::*;
use gpui_component::table::{Column, ColumnFixed, ColumnSort, TableDelegate, TableState};
use gpui_component::{h_flex, Icon, IconName};
use magekit_core::FileEntry;
use std::path::PathBuf;

/// File table delegate for rendering file entries
pub struct FileTableDelegate {
    entries: Vec<FileEntry>,
    columns: Vec<Column>,
    on_open: Option<Box<dyn Fn(PathBuf) + 'static>>,
}

impl FileTableDelegate {
    pub fn new(entries: Vec<FileEntry>) -> Self {
        let columns = vec![
            Column::new("name", "名称")
                .width(300.)
                .fixed(ColumnFixed::Left)
                .sortable(),
            Column::new("type", "类型")
                .width(80.),
            Column::new("size", "大小")
                .width(80.)
                .sortable(),
            Column::new("modified", "更新日")
                .width(120.)
                .sortable(),
        ];

        Self {
            entries,
            columns,
            on_open: None,
        }
    }

    pub fn on_open(mut self, callback: impl Fn(PathBuf) + 'static) -> Self {
        self.on_open = Some(Box::new(callback));
        self
    }

    pub fn update_entries(&mut self, entries: Vec<FileEntry>) {
        self.entries = entries;
    }

    pub fn get_entry(&self, index: usize) -> Option<&FileEntry> {
        self.entries.get(index)
    }

    fn format_size(size: u64) -> String {
        if size == 0 {
            return "-".to_string();
        }

        const KB: u64 = 1024;
        const MB: u64 = KB * 1024;
        const GB: u64 = MB * 1024;

        if size >= GB {
            format!("{:.1} GB", size as f64 / GB as f64)
        } else if size >= MB {
            format!("{:.1} MB", size as f64 / MB as f64)
        } else if size >= KB {
            format!("{:.1} KB", size as f64 / KB as f64)
        } else {
            format!("{} B", size)
        }
    }

    fn format_date(time: Option<std::time::SystemTime>) -> String {
        match time {
            Some(t) => {
                let datetime: chrono::DateTime<chrono::Local> = t.into();
                datetime.format("%Y/%m/%d").to_string()
            }
            None => "-".to_string(),
        }
    }

    fn get_file_type(entry: &FileEntry) -> String {
        if entry.is_dir {
            "文件夹".to_string()
        } else {
            entry.path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_uppercase())
                .unwrap_or_else(|| "文件".to_string())
        }
    }
}

impl TableDelegate for FileTableDelegate {
    fn columns_count(&self, _cx: &App) -> usize {
        self.columns.len()
    }

    fn rows_count(&self, _cx: &App) -> usize {
        self.entries.len()
    }

    fn column(&self, col_ix: usize, _cx: &App) -> &Column {
        &self.columns[col_ix]
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _window: &mut Window,
        _cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let entry = &self.entries[row_ix];
        let col = &self.columns[col_ix];

        match col.key.as_ref() {
            "name" => {
                let icon = if entry.is_dir {
                    IconName::Folder
                } else {
                    IconName::File
                };
                let name = entry.path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("Unknown")
                    .to_string();

                h_flex()
                    .gap_2()
                    .items_center()
                    .child(Icon::new(icon).size_4())
                    .child(name)
                    .into_any_element()
            }
            "type" => {
                div()
                    .child(Self::get_file_type(entry))
                    .into_any_element()
            }
            "size" => {
                let size = if entry.is_dir {
                    "-".to_string()
                } else {
                    Self::format_size(entry.size)
                };
                div().child(size).into_any_element()
            }
            "modified" => {
                div()
                    .child(Self::format_date(entry.modified))
                    .into_any_element()
            }
            _ => div().into_any_element(),
        }
    }

    fn perform_sort(
        &mut self,
        col_ix: usize,
        sort: ColumnSort,
        _window: &mut Window,
        _cx: &mut Context<TableState<Self>>,
    ) {
        let col = &self.columns[col_ix];

        match (col.key.as_ref(), sort) {
            ("name", ColumnSort::Ascending) => {
                self.entries.sort_by(|a, b| {
                    // Directories first, then by name
                    match (a.is_dir, b.is_dir) {
                        (true, false) => std::cmp::Ordering::Less,
                        (false, true) => std::cmp::Ordering::Greater,
                        _ => a.path.file_name().cmp(&b.path.file_name()),
                    }
                });
            }
            ("name", ColumnSort::Descending) => {
                self.entries.sort_by(|a, b| {
                    match (a.is_dir, b.is_dir) {
                        (true, false) => std::cmp::Ordering::Less,
                        (false, true) => std::cmp::Ordering::Greater,
                        _ => b.path.file_name().cmp(&a.path.file_name()),
                    }
                });
            }
            ("size", ColumnSort::Ascending) => {
                self.entries.sort_by(|a, b| a.size.cmp(&b.size));
            }
            ("size", ColumnSort::Descending) => {
                self.entries.sort_by(|a, b| b.size.cmp(&a.size));
            }
            ("modified", ColumnSort::Ascending) => {
                self.entries.sort_by(|a, b| a.modified.cmp(&b.modified));
            }
            ("modified", ColumnSort::Descending) => {
                self.entries.sort_by(|a, b| b.modified.cmp(&a.modified));
            }
            _ => {}
        }
    }
}
