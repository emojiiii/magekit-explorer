//! Tantivy-based file indexer for fast repeated searches
//!
//! This module provides:
//! - Schema definition for file metadata
//! - Full index building
//! - Incremental updates
//! - Query parsing and execution

use std::path::{Path, PathBuf};
use std::sync::Arc;
use tantivy::collector::TopDocs;
use tantivy::query::QueryParser;
use tantivy::schema::*;
use tantivy::{doc, Index, IndexReader, IndexWriter, ReloadPolicy, TantivyDocument};
use tokio::sync::RwLock;

/// Schema field names
const FIELD_PATH: &str = "path";
const FIELD_NAME: &str = "name";
const FIELD_EXTENSION: &str = "extension";
const FIELD_IS_DIR: &str = "is_dir";
const FIELD_SIZE: &str = "size";
const FIELD_MODIFIED: &str = "modified";

/// Index configuration
#[derive(Debug, Clone)]
pub struct IndexConfig {
    /// Directory to store the index
    pub index_dir: PathBuf,
    /// Directories to index
    pub roots: Vec<PathBuf>,
    /// Memory budget for indexing (in bytes)
    pub memory_budget: usize,
}

impl Default for IndexConfig {
    fn default() -> Self {
        let index_dir = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("magekit")
            .join("index");

        Self {
            index_dir,
            roots: Vec::new(),
            memory_budget: 50_000_000, // 50MB
        }
    }
}

/// File indexer using Tantivy
pub struct FileIndexer {
    index: Index,
    reader: IndexReader,
    writer: Arc<RwLock<IndexWriter>>,
    config: IndexConfig,
    // Schema fields
    path_field: Field,
    name_field: Field,
    extension_field: Field,
    is_dir_field: Field,
    size_field: Field,
    modified_field: Field,
}

impl FileIndexer {
    /// Create a new file indexer
    pub fn new(config: IndexConfig) -> Result<Self, IndexError> {
        // Create index directory if it doesn't exist
        std::fs::create_dir_all(&config.index_dir)?;

        // Build schema
        let mut schema_builder = Schema::builder();

        let path_field = schema_builder.add_text_field(FIELD_PATH, STRING | STORED);
        let name_field = schema_builder.add_text_field(FIELD_NAME, TEXT | STORED);
        let extension_field = schema_builder.add_text_field(FIELD_EXTENSION, STRING | STORED);
        let is_dir_field = schema_builder.add_bool_field(FIELD_IS_DIR, STORED);
        let size_field = schema_builder.add_u64_field(FIELD_SIZE, STORED | INDEXED);
        let modified_field = schema_builder.add_u64_field(FIELD_MODIFIED, STORED | INDEXED);

        let schema = schema_builder.build();

        // Open or create index
        let index = Index::open_or_create(
            tantivy::directory::MmapDirectory::open(&config.index_dir)?,
            schema.clone(),
        )?;

        let reader = index
            .reader_builder()
            .reload_policy(ReloadPolicy::OnCommitWithDelay)
            .try_into()?;

        let writer = index.writer(config.memory_budget)?;

        Ok(Self {
            index,
            reader,
            writer: Arc::new(RwLock::new(writer)),
            config,
            path_field,
            name_field,
            extension_field,
            is_dir_field,
            size_field,
            modified_field,
        })
    }

    /// Build a full index from the configured roots
    pub async fn build_full_index(&self) -> Result<IndexStats, IndexError> {
        self.build_index_for_roots(&self.config.roots.clone()).await
    }

    /// Build a full index from the specified roots
    pub async fn build_index_for_roots(&self, roots: &[PathBuf]) -> Result<IndexStats, IndexError> {
        let mut stats = IndexStats::default();

        // Clear existing index
        {
            let mut writer = self.writer.write().await;
            writer.delete_all_documents()?;
            writer.commit()?;
        }

        // Index each root
        for root in roots {
            if root.exists() {
                self.index_directory(root, &mut stats).await?;
            }
        }

        // Commit changes
        {
            let mut writer = self.writer.write().await;
            writer.commit()?;
        }

        // Reload reader to see the new documents
        self.reader.reload()?;

        Ok(stats)
    }

    /// Index a single directory recursively
    async fn index_directory(&self, dir: &Path, stats: &mut IndexStats) -> Result<(), IndexError> {
        let entries = match std::fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(e) => {
                tracing::warn!("Failed to read directory {:?}: {}", dir, e);
                stats.errors += 1;
                return Ok(());
            }
        };

        for entry in entries.flatten() {
            let path = entry.path();
            let metadata = match entry.metadata() {
                Ok(m) => m,
                Err(_) => continue,
            };

            // Index this entry
            self.index_entry(&path, &metadata).await?;
            stats.files_indexed += 1;

            // Recurse into directories
            if metadata.is_dir() {
                // Use Box::pin for recursive async
                Box::pin(self.index_directory(&path, stats)).await?;
            }
        }

        Ok(())
    }

    /// Index a single file entry
    async fn index_entry(&self, path: &Path, metadata: &std::fs::Metadata) -> Result<(), IndexError> {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();

        let extension = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_string();

        let modified = metadata
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let doc = doc!(
            self.path_field => path.to_string_lossy().to_string(),
            self.name_field => name,
            self.extension_field => extension,
            self.is_dir_field => metadata.is_dir(),
            self.size_field => metadata.len(),
            self.modified_field => modified
        );

        let writer = self.writer.read().await;
        writer.add_document(doc)?;

        Ok(())
    }

    /// Search the index
    pub fn search(&self, query_str: &str, limit: usize) -> Result<Vec<SearchHit>, IndexError> {
        let searcher = self.reader.searcher();
        let query_parser = QueryParser::for_index(&self.index, vec![self.name_field]);

        let query = query_parser.parse_query(query_str)?;
        let top_docs = searcher.search(&query, &TopDocs::with_limit(limit))?;

        let mut results = Vec::new();
        for (_score, doc_address) in top_docs {
            let doc: TantivyDocument = searcher.doc(doc_address)?;

            let path = doc
                .get_first(self.path_field)
                .and_then(|v| v.as_str())
                .map(PathBuf::from)
                .unwrap_or_default();

            let name = doc
                .get_first(self.name_field)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();

            let extension = doc
                .get_first(self.extension_field)
                .and_then(|v| v.as_str())
                .map(String::from);

            let is_dir = doc
                .get_first(self.is_dir_field)
                .and_then(|v| v.as_bool())
                .unwrap_or(false);

            let size = doc
                .get_first(self.size_field)
                .and_then(|v| v.as_u64())
                .unwrap_or(0);

            results.push(SearchHit {
                path,
                name,
                extension,
                is_dir,
                size,
            });
        }

        Ok(results)
    }

    /// Add a single file to the index
    pub async fn add_file(&self, path: &Path) -> Result<(), IndexError> {
        let metadata = std::fs::metadata(path)?;
        self.index_entry(path, &metadata).await?;

        let mut writer = self.writer.write().await;
        writer.commit()?;
        drop(writer);

        self.reader.reload()?;

        Ok(())
    }

    /// Remove a file from the index
    pub async fn remove_file(&self, path: &Path) -> Result<(), IndexError> {
        let path_str = path.to_string_lossy().to_string();
        let term = tantivy::Term::from_field_text(self.path_field, &path_str);

        let mut writer = self.writer.write().await;
        writer.delete_term(term);
        writer.commit()?;
        drop(writer);

        self.reader.reload()?;

        Ok(())
    }

    /// Update a file in the index
    pub async fn update_file(&self, path: &Path) -> Result<(), IndexError> {
        self.remove_file(path).await?;
        self.add_file(path).await?;
        Ok(())
    }

    /// Get index statistics
    pub fn stats(&self) -> IndexStats {
        let searcher = self.reader.searcher();
        IndexStats {
            files_indexed: searcher.num_docs() as usize,
            ..Default::default()
        }
    }

    /// Clear the entire index
    pub async fn clear(&self) -> Result<(), IndexError> {
        let mut writer = self.writer.write().await;
        writer.delete_all_documents()?;
        writer.commit()?;
        drop(writer);

        self.reader.reload()?;

        Ok(())
    }
}

/// Search result from the index
#[derive(Debug, Clone)]
pub struct SearchHit {
    pub path: PathBuf,
    pub name: String,
    pub extension: Option<String>,
    pub is_dir: bool,
    pub size: u64,
}

/// Index statistics
#[derive(Debug, Clone, Default)]
pub struct IndexStats {
    pub files_indexed: usize,
    pub errors: usize,
}

/// Index error type
#[derive(Debug)]
pub enum IndexError {
    Io(std::io::Error),
    Tantivy(tantivy::TantivyError),
    Query(tantivy::query::QueryParserError),
}

impl std::fmt::Display for IndexError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IndexError::Io(e) => write!(f, "IO error: {}", e),
            IndexError::Tantivy(e) => write!(f, "Tantivy error: {}", e),
            IndexError::Query(e) => write!(f, "Query error: {}", e),
        }
    }
}

impl std::error::Error for IndexError {}

impl From<std::io::Error> for IndexError {
    fn from(e: std::io::Error) -> Self {
        IndexError::Io(e)
    }
}

impl From<tantivy::TantivyError> for IndexError {
    fn from(e: tantivy::TantivyError) -> Self {
        IndexError::Tantivy(e)
    }
}

impl From<tantivy::query::QueryParserError> for IndexError {
    fn from(e: tantivy::query::QueryParserError) -> Self {
        IndexError::Query(e)
    }
}

impl From<tantivy::directory::error::OpenDirectoryError> for IndexError {
    fn from(e: tantivy::directory::error::OpenDirectoryError) -> Self {
        IndexError::Tantivy(tantivy::TantivyError::from(e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_create_indexer() {
        let temp_dir = TempDir::new().unwrap();
        let config = IndexConfig {
            index_dir: temp_dir.path().to_path_buf(),
            roots: vec![],
            memory_budget: 15_000_000, // Minimum required by Tantivy
        };

        let indexer = FileIndexer::new(config);
        assert!(indexer.is_ok());
    }

    #[tokio::test]
    async fn test_index_and_search() {
        let temp_dir = TempDir::new().unwrap();
        let test_dir = TempDir::new().unwrap();

        // Create test files
        std::fs::write(test_dir.path().join("hello.txt"), "Hello World").unwrap();
        std::fs::write(test_dir.path().join("world.txt"), "World").unwrap();
        std::fs::create_dir(test_dir.path().join("subdir")).unwrap();

        let config = IndexConfig {
            index_dir: temp_dir.path().to_path_buf(),
            roots: vec![test_dir.path().to_path_buf()],
            memory_budget: 15_000_000, // Minimum required by Tantivy
        };

        let indexer = FileIndexer::new(config).unwrap();
        let stats = indexer.build_full_index().await.unwrap();

        assert!(stats.files_indexed >= 3);

        // Search for "hello"
        let results = indexer.search("hello", 10).unwrap();
        assert!(!results.is_empty());
        assert!(results.iter().any(|r| r.name.contains("hello")));
    }
}
