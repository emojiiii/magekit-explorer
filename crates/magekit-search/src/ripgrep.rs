//! ripgrep integration for content search
//!
//! Provides streaming search results using ripgrep.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::mpsc;

/// A search result from ripgrep
#[derive(Debug, Clone)]
pub struct SearchResult {
    /// Path to the file
    pub path: PathBuf,
    /// Line number (1-indexed)
    pub line_number: usize,
    /// The matching line content
    pub line_content: String,
    /// Column where match starts (1-indexed)
    pub column: Option<usize>,
}

/// Search options for ripgrep
#[derive(Debug, Clone)]
pub struct SearchOptions {
    /// Search pattern (regex)
    pub pattern: String,
    /// Root directory to search in
    pub root: PathBuf,
    /// Case insensitive search
    pub ignore_case: bool,
    /// Search hidden files
    pub hidden: bool,
    /// Follow symlinks
    pub follow_symlinks: bool,
    /// File type filter (e.g., "rust", "py")
    pub file_type: Option<String>,
    /// Glob pattern to include
    pub glob: Option<String>,
    /// Maximum number of results
    pub max_results: Option<usize>,
}

impl Default for SearchOptions {
    fn default() -> Self {
        Self {
            pattern: String::new(),
            root: PathBuf::from("."),
            ignore_case: true,
            hidden: false,
            follow_symlinks: false,
            file_type: None,
            glob: None,
            max_results: Some(1000),
        }
    }
}

/// Search handle for cancellation
pub struct SearchHandle {
    cancel_tx: mpsc::Sender<()>,
}

impl SearchHandle {
    /// Cancel the search
    pub async fn cancel(&self) {
        let _ = self.cancel_tx.send(()).await;
    }
}

/// Start a streaming search using ripgrep
///
/// Returns a receiver for search results and a handle for cancellation.
pub fn search_stream(
    options: SearchOptions,
) -> (mpsc::Receiver<SearchResult>, SearchHandle) {
    let (result_tx, result_rx) = mpsc::channel(100);
    let (cancel_tx, mut cancel_rx) = mpsc::channel(1);

    tokio::spawn(async move {
        if let Err(e) = run_search(options, result_tx, &mut cancel_rx).await {
            tracing::error!("Search error: {}", e);
        }
    });

    (result_rx, SearchHandle { cancel_tx })
}

async fn run_search(
    options: SearchOptions,
    result_tx: mpsc::Sender<SearchResult>,
    cancel_rx: &mut mpsc::Receiver<()>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut cmd = Command::new("rg");

    // Basic options
    cmd.arg("--json")
        .arg("--line-number")
        .arg("--column");

    // Case sensitivity
    if options.ignore_case {
        cmd.arg("--ignore-case");
    }

    // Hidden files
    if options.hidden {
        cmd.arg("--hidden");
    }

    // Follow symlinks
    if options.follow_symlinks {
        cmd.arg("--follow");
    }

    // File type filter
    if let Some(ref file_type) = options.file_type {
        cmd.arg("--type").arg(file_type);
    }

    // Glob pattern
    if let Some(ref glob) = options.glob {
        cmd.arg("--glob").arg(glob);
    }

    // Max results
    if let Some(max) = options.max_results {
        cmd.arg("--max-count").arg(max.to_string());
    }

    // Pattern and path
    cmd.arg(&options.pattern).arg(&options.root);

    // Setup process
    cmd.stdout(Stdio::piped()).stderr(Stdio::null());

    let mut child = cmd.spawn()?;
    let stdout = child.stdout.take().ok_or("Failed to capture stdout")?;
    let mut reader = BufReader::new(stdout).lines();

    let mut count = 0;
    let max_results = options.max_results.unwrap_or(usize::MAX);

    loop {
        tokio::select! {
            _ = cancel_rx.recv() => {
                tracing::debug!("Search cancelled");
                let _ = child.kill().await;
                break;
            }
            line = reader.next_line() => {
                match line {
                    Ok(Some(line)) => {
                        if let Some(result) = parse_rg_json(&line) {
                            if result_tx.send(result).await.is_err() {
                                break;
                            }
                            count += 1;
                            if count >= max_results {
                                let _ = child.kill().await;
                                break;
                            }
                        }
                    }
                    Ok(None) => break,
                    Err(e) => {
                        tracing::error!("Error reading rg output: {}", e);
                        break;
                    }
                }
            }
        }
    }

    let _ = child.wait().await;
    tracing::debug!("Search completed with {} results", count);
    Ok(())
}

fn parse_rg_json(line: &str) -> Option<SearchResult> {
    let json: serde_json::Value = serde_json::from_str(line).ok()?;

    // Only process "match" type messages
    if json.get("type")?.as_str()? != "match" {
        return None;
    }

    let data = json.get("data")?;
    let path = PathBuf::from(data.get("path")?.get("text")?.as_str()?);
    let line_number = data.get("line_number")?.as_u64()? as usize;

    let lines = data.get("lines")?;
    let line_content = lines.get("text")?.as_str()?.trim_end().to_string();

    // Get column from first submatch
    let column = data
        .get("submatches")
        .and_then(|s| s.as_array())
        .and_then(|arr| arr.first())
        .and_then(|m| m.get("start"))
        .and_then(|s| s.as_u64())
        .map(|c| c as usize + 1);

    Some(SearchResult {
        path,
        line_number,
        line_content,
        column,
    })
}

/// Check if ripgrep is available
pub fn is_ripgrep_available() -> bool {
    std::process::Command::new("rg")
        .arg("--version")
        .output()
        .is_ok()
}

/// Search for files by name (not content)
pub async fn search_files_by_name(
    root: &Path,
    pattern: &str,
    max_results: usize,
) -> Vec<PathBuf> {
    let mut results = Vec::new();

    // Use fd if available, otherwise fall back to find
    let output = if is_fd_available() {
        Command::new("fd")
            .arg("--type")
            .arg("f")
            .arg("--max-results")
            .arg(max_results.to_string())
            .arg(pattern)
            .arg(root)
            .output()
            .await
    } else {
        Command::new("find")
            .arg(root)
            .arg("-type")
            .arg("f")
            .arg("-name")
            .arg(format!("*{}*", pattern))
            .output()
            .await
    };

    if let Ok(output) = output {
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines().take(max_results) {
            if !line.is_empty() {
                results.push(PathBuf::from(line));
            }
        }
    }

    results
}

fn is_fd_available() -> bool {
    std::process::Command::new("fd")
        .arg("--version")
        .output()
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ripgrep_available() {
        // This test just checks if the function runs without panic
        let _ = is_ripgrep_available();
    }

    #[test]
    fn test_parse_rg_json() {
        let json = r#"{"type":"match","data":{"path":{"text":"/test/file.rs"},"lines":{"text":"fn main() {\n"},"line_number":1,"submatches":[{"match":{"text":"main"},"start":3,"end":7}]}}"#;
        let result = parse_rg_json(json);
        assert!(result.is_some());
        let result = result.unwrap();
        assert_eq!(result.path, PathBuf::from("/test/file.rs"));
        assert_eq!(result.line_number, 1);
        assert_eq!(result.column, Some(4)); // 1-indexed
    }
}
