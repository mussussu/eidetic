use anyhow::{Context, Result};
use chrono::Utc;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Represents a screenshot stored in the database
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Screenshot {
    pub id: i64,
    pub path: String,
    pub timestamp: i64,
    pub ocr_text: Option<String>,
    pub thumbnail_path: Option<String>,
}

/// Database statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stats {
    pub total_screenshots: i64,
    pub total_size_mb: f64,
    pub oldest_date: Option<i64>,
    pub newest_date: Option<i64>,
}

/// Search result with similarity score
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub screenshot: Screenshot,
    pub similarity: f64,
}

/// Represents a watched folder in the database
#[derive(Debug, Clone, Serialize)]
pub struct WatchedFolder {
    pub id: i64,
    pub path: String,
    pub added_at: i64,
    pub is_active: bool,
}

/// Main database interface
pub struct Database {
    conn: Connection,
}

impl Database {
    /// Initialize database in the application's local data directory
    pub fn new(db_path: PathBuf) -> Result<Self> {
        #[cfg(debug_assertions)]
        println!("[DB] Initializing database at: {:?}", db_path);

        // Ensure parent directory exists
        if let Some(parent) = db_path.parent() {
            #[cfg(debug_assertions)]
            println!("[DB] Creating parent directory: {:?}", parent);
            std::fs::create_dir_all(parent)
                .context("Failed to create database directory")?;
            #[cfg(debug_assertions)]
            println!("[DB] ✅ Parent directory created/verified");
        }

        #[cfg(debug_assertions)]
        println!("[DB] Opening SQLite connection...");
        let conn = Connection::open(&db_path)
            .context(format!("Failed to open database at {:?}", db_path))?;
        #[cfg(debug_assertions)]
        println!("[DB] ✅ SQLite connection opened");

        let db = Database { conn };

        #[cfg(debug_assertions)]
        println!("[DB] Creating tables...");
        db.create_tables()?;
        #[cfg(debug_assertions)]
        println!("[DB] ✅ Database initialization complete");

        Ok(db)
    }

    /// Create database tables if they don't exist
    fn create_tables(&self) -> Result<()> {
        #[cfg(debug_assertions)]
        println!("[DB] Creating images table...");
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS images (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                path TEXT NOT NULL UNIQUE,
                timestamp INTEGER NOT NULL,
                ocr_text TEXT,
                thumbnail_path TEXT,
                embedding BLOB
            )",
            [],
        ).context("Failed to create images table")?;
        #[cfg(debug_assertions)]
        println!("[DB] ✅ Images table created successfully");

        // Create index on timestamp for faster queries
        #[cfg(debug_assertions)]
        println!("[DB] Creating timestamp index...");
        self.conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_timestamp ON images(timestamp DESC)",
            [],
        ).context("Failed to create timestamp index")?;
        #[cfg(debug_assertions)]
        println!("[DB] ✅ Timestamp index created successfully");

        // Create watched_folders table
        #[cfg(debug_assertions)]
        println!("[DB] Creating watched_folders table...");
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS watched_folders (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                path TEXT UNIQUE NOT NULL,
                added_at INTEGER NOT NULL,
                is_active INTEGER DEFAULT 1
            )",
            [],
        ).context("Failed to create watched_folders table")?;
        #[cfg(debug_assertions)]
        println!("[DB] ✅ Watched_folders table created successfully");

        // Insert default folder (~/Pictures/Screenshots) if table is empty
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM watched_folders",
            [],
            |row| row.get(0),
        ).context("Failed to check watched_folders count")?;

        if count == 0 {
            // Get home directory and construct default path
            if let Some(home_dir) = dirs::home_dir() {
                let default_path = home_dir.join("Pictures").join("Screenshots");
                let default_path_str = default_path.to_string_lossy().to_string();
                let timestamp = Utc::now().timestamp();

                self.conn.execute(
                    "INSERT INTO watched_folders (path, added_at, is_active) VALUES (?1, ?2, 1)",
                    params![default_path_str, timestamp],
                ).context("Failed to insert default watched folder")?;

                println!("[DB] Added default watched folder: {}", default_path_str);
            }
        }

        Ok(())
    }

    /// Insert a new screenshot into the database
    ///
    /// # Arguments
    /// * `path` - Full path to the screenshot file
    /// * `ocr_text` - Optional OCR-extracted text from the screenshot
    /// * `thumbnail_path` - Optional path to generated thumbnail
    /// * `embedding` - Optional 512-dimensional vector embedding (as Vec<f32>)
    pub fn insert_screenshot(
        &self,
        path: &str,
        ocr_text: Option<&str>,
        thumbnail_path: Option<&str>,
        embedding: Option<&[f32]>,
    ) -> Result<i64> {
        #[cfg(debug_assertions)]
        println!("[DB] 💾 insert_screenshot called for: {}", path);

        let timestamp = Utc::now().timestamp();

        // Convert embedding to bytes if provided
        let embedding_blob: Option<Vec<u8>> = embedding.map(|emb| {
            emb.iter()
                .flat_map(|f| f.to_le_bytes())
                .collect()
        });

        #[cfg(debug_assertions)]
        println!("[DB] 💾 Executing INSERT INTO images...");

        self.conn.execute(
            "INSERT INTO images (path, timestamp, ocr_text, thumbnail_path, embedding)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![path, timestamp, ocr_text, thumbnail_path, embedding_blob],
        ).context("Failed to insert screenshot")?;

        let id = self.conn.last_insert_rowid();

        #[cfg(debug_assertions)]
        println!("[DB] ✅ INSERT successful! New screenshot ID: {}", id);

        Ok(id)
    }

    /// Search screenshots by vector similarity using cosine similarity
    ///
    /// # Arguments
    /// * `query_embedding` - Query vector (512-dimensional)
    /// * `limit` - Maximum number of results to return
    ///
    /// Returns results sorted by similarity (highest first)
    pub fn search_by_vector(
        &self,
        query_embedding: &[f32],
        limit: usize,
    ) -> Result<Vec<SearchResult>> {
        // Verify embedding dimension
        if query_embedding.len() != 512 {
            anyhow::bail!(
                "Invalid query embedding dimension: expected 512, got {}",
                query_embedding.len()
            );
        }

        let mut stmt = self.conn.prepare(
            "SELECT id, path, timestamp, ocr_text, thumbnail_path, embedding
             FROM images
             WHERE embedding IS NOT NULL"
        ).context("Failed to prepare search query")?;

        let mut results: Vec<SearchResult> = Vec::new();

        let rows = stmt.query_map([], |row| {
            let id: i64 = row.get(0)?;
            let path: String = row.get(1)?;
            let timestamp: i64 = row.get(2)?;
            let ocr_text: Option<String> = row.get(3)?;
            let thumbnail_path: Option<String> = row.get(4)?;
            let embedding_blob: Option<Vec<u8>> = row.get(5)?;

            Ok((
                Screenshot {
                    id,
                    path,
                    timestamp,
                    ocr_text,
                    thumbnail_path,
                },
                embedding_blob,
            ))
        }).context("Failed to execute search query")?;

        for row_result in rows {
            let (screenshot, embedding_blob) = row_result
                .context("Failed to read row")?;

            if let Some(blob) = embedding_blob {
                // Convert bytes back to f32 vector
                let stored_embedding: Vec<f32> = blob
                    .chunks_exact(4)
                    .map(|chunk| {
                        f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]])
                    })
                    .collect();

                // Calculate cosine similarity
                let similarity = cosine_similarity(query_embedding, &stored_embedding);

                results.push(SearchResult {
                    screenshot,
                    similarity,
                });
            }
        }

        // Sort by similarity (highest first)
        results.sort_by(|a, b| {
            b.similarity.partial_cmp(&a.similarity).unwrap_or(std::cmp::Ordering::Equal)
        });

        // Log top results for debugging
        if !results.is_empty() {
            println!("[DB] Search found {} total results (score range: {:.3} - {:.3})",
                results.len(),
                results.first().unwrap().similarity,
                results.last().unwrap().similarity
            );

            // Show top 10 results with scores
            println!("[DB] Top 10 results:");
            for (i, result) in results.iter().take(10).enumerate() {
                let filename = std::path::Path::new(&result.screenshot.path)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(&result.screenshot.path);
                println!("[DB]   {}. {:.3} - {}", i + 1, result.similarity, filename);
            }
        }

        // Note: CLIP similarity scores for screenshots typically range 0.19-0.25
        // This is expected behavior - screenshots are visually similar (UI/text/browsers)
        // We rely on relative ranking rather than absolute thresholds

        // Limit results
        results.truncate(limit);

        Ok(results)
    }

    /// Get the N most recent screenshots
    pub fn get_recent(&self, limit: usize) -> Result<Vec<Screenshot>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, path, timestamp, ocr_text, thumbnail_path
             FROM images
             ORDER BY timestamp DESC
             LIMIT ?1"
        ).context("Failed to prepare recent query")?;

        let screenshots = stmt.query_map(params![limit as i64], |row| {
            Ok(Screenshot {
                id: row.get(0)?,
                path: row.get(1)?,
                timestamp: row.get(2)?,
                ocr_text: row.get(3)?,
                thumbnail_path: row.get(4)?,
            })
        })
        .context("Failed to execute recent query")?
        .collect::<Result<Vec<_>, _>>()
        .context("Failed to collect screenshots")?;

        Ok(screenshots)
    }

    /// Get database statistics
    pub fn get_stats(&self) -> Result<Stats> {
        // Get total count
        let total_screenshots: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM images",
            [],
            |row| row.get(0),
        ).context("Failed to get screenshot count")?;

        // Get oldest and newest timestamps
        let (oldest_date, newest_date): (Option<i64>, Option<i64>) = self.conn.query_row(
            "SELECT MIN(timestamp), MAX(timestamp) FROM images",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ).context("Failed to get date range")?;

        // Calculate total size by checking file sizes
        let mut total_size_bytes: u64 = 0;
        let mut stmt = self.conn.prepare("SELECT path FROM images")
            .context("Failed to prepare size query")?;

        let paths = stmt.query_map([], |row| {
            let path: String = row.get(0)?;
            Ok(path)
        })
        .context("Failed to execute size query")?;

        for path_result in paths {
            if let Ok(path) = path_result {
                if let Ok(metadata) = std::fs::metadata(&path) {
                    total_size_bytes += metadata.len();
                }
            }
        }

        let total_size_mb = total_size_bytes as f64 / (1024.0 * 1024.0);

        Ok(Stats {
            total_screenshots,
            total_size_mb,
            oldest_date,
            newest_date,
        })
    }

    /// Delete a screenshot by ID
    pub fn delete_screenshot(&self, id: i64) -> Result<()> {
        let rows_affected = self.conn.execute(
            "DELETE FROM images WHERE id = ?1",
            params![id],
        ).context("Failed to delete screenshot")?;

        if rows_affected == 0 {
            anyhow::bail!("Screenshot with id {} not found", id);
        }

        Ok(())
    }

    /// Get a screenshot by ID
    pub fn get_screenshot(&self, id: i64) -> Result<Option<Screenshot>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, path, timestamp, ocr_text, thumbnail_path
             FROM images
             WHERE id = ?1"
        ).context("Failed to prepare get screenshot query")?;

        let screenshot = stmt.query_row(params![id], |row| {
            Ok(Screenshot {
                id: row.get(0)?,
                path: row.get(1)?,
                timestamp: row.get(2)?,
                ocr_text: row.get(3)?,
                thumbnail_path: row.get(4)?,
            })
        });

        match screenshot {
            Ok(s) => Ok(Some(s)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e).context("Failed to get screenshot"),
        }
    }

    /// Update the embedding for a screenshot
    ///
    /// # Arguments
    /// * `id` - Screenshot ID
    /// * `embedding` - New 512-dimensional embedding vector
    pub fn update_embedding(&self, id: i64, embedding: &[f32]) -> Result<()> {
        if embedding.len() != 512 {
            anyhow::bail!("Invalid embedding dimension: expected 512, got {}", embedding.len());
        }

        // Convert f32 vector to bytes (4 bytes per float)
        let embedding_blob: Vec<u8> = embedding
            .iter()
            .flat_map(|&f| f.to_le_bytes())
            .collect();

        let rows_affected = self.conn.execute(
            "UPDATE images SET embedding = ?1 WHERE id = ?2",
            params![embedding_blob, id],
        ).context("Failed to update embedding")?;

        if rows_affected == 0 {
            anyhow::bail!("Screenshot with id {} not found", id);
        }

        Ok(())
    }

    /// Check if a screenshot already exists by path
    pub fn screenshot_exists(&self, path: &str) -> Result<bool> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM images WHERE path = ?1",
            params![path],
            |row| row.get(0),
        ).context("Failed to check screenshot existence")?;

        Ok(count > 0)
    }

    /// Add a new folder to watch
    ///
    /// # Arguments
    /// * `path` - Full path to the folder to watch
    ///
    /// # Returns
    /// Ok(()) on success, or error if the folder already exists
    pub fn add_watched_folder(&self, path: String) -> Result<()> {
        let timestamp = Utc::now().timestamp();

        self.conn.execute(
            "INSERT INTO watched_folders (path, added_at, is_active) VALUES (?1, ?2, 1)",
            params![path, timestamp],
        ).context("Failed to add watched folder")?;

        println!("[DB] Added watched folder: {}", path);

        Ok(())
    }

    /// Get all watched folders
    ///
    /// # Returns
    /// Vector of all watched folders (both active and inactive)
    pub fn get_watched_folders(&self) -> Result<Vec<WatchedFolder>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, path, added_at, is_active FROM watched_folders ORDER BY added_at ASC"
        ).context("Failed to prepare get watched folders query")?;

        let folders = stmt.query_map([], |row| {
            Ok(WatchedFolder {
                id: row.get(0)?,
                path: row.get(1)?,
                added_at: row.get(2)?,
                is_active: row.get::<_, i64>(3)? != 0,
            })
        })
        .context("Failed to execute get watched folders query")?
        .collect::<Result<Vec<_>, _>>()
        .context("Failed to collect watched folders")?;

        Ok(folders)
    }

    /// Remove a watched folder by ID
    ///
    /// # Arguments
    /// * `id` - Watched folder ID to remove
    ///
    /// # Returns
    /// Ok(()) on success, or error if the folder doesn't exist
    pub fn remove_watched_folder(&self, id: i64) -> Result<()> {
        let rows_affected = self.conn.execute(
            "DELETE FROM watched_folders WHERE id = ?1",
            params![id],
        ).context("Failed to remove watched folder")?;

        if rows_affected == 0 {
            anyhow::bail!("Watched folder with id {} not found", id);
        }

        println!("[DB] Removed watched folder with id: {}", id);

        Ok(())
    }
}

/// Calculate cosine similarity between two vectors
///
/// Cosine similarity measures the cosine of the angle between two vectors,
/// ranging from -1 (opposite) to 1 (identical), with 0 being orthogonal.
///
/// Formula: similarity = (A · B) / (||A|| * ||B||)
pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f64 {
    if a.len() != b.len() {
        return 0.0; // Invalid comparison
    }

    if a.is_empty() {
        return 0.0;
    }

    // Calculate dot product (A · B)
    let dot_product: f32 = a.iter()
        .zip(b.iter())
        .map(|(x, y)| x * y)
        .sum();

    // Calculate magnitude of A (||A||)
    let magnitude_a: f32 = a.iter()
        .map(|x| x * x)
        .sum::<f32>()
        .sqrt();

    // Calculate magnitude of B (||B||)
    let magnitude_b: f32 = b.iter()
        .map(|x| x * x)
        .sum::<f32>()
        .sqrt();

    // Avoid division by zero
    if magnitude_a == 0.0 || magnitude_b == 0.0 {
        return 0.0;
    }

    // Return cosine similarity
    (dot_product / (magnitude_a * magnitude_b)) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cosine_similarity_identical() {
        let a = vec![1.0, 2.0, 3.0, 4.0];
        let b = vec![1.0, 2.0, 3.0, 4.0];
        let sim = cosine_similarity(&a, &b);
        assert!((sim - 1.0).abs() < 0.0001);
    }

    #[test]
    fn test_cosine_similarity_orthogonal() {
        let a = vec![1.0, 0.0];
        let b = vec![0.0, 1.0];
        let sim = cosine_similarity(&a, &b);
        assert!((sim - 0.0).abs() < 0.0001);
    }

    #[test]
    fn test_cosine_similarity_opposite() {
        let a = vec![1.0, 2.0, 3.0];
        let b = vec![-1.0, -2.0, -3.0];
        let sim = cosine_similarity(&a, &b);
        assert!((sim - (-1.0)).abs() < 0.0001);
    }

    #[test]
    fn test_database_creation() {
        let temp_dir = std::env::temp_dir();
        let db_path = temp_dir.join("test_eidetic.db");

        // Clean up if exists
        let _ = std::fs::remove_file(&db_path);

        let db = Database::new(db_path.clone()).unwrap();
        assert!(db_path.exists());

        // Clean up
        let _ = std::fs::remove_file(&db_path);
    }

    #[test]
    fn test_insert_and_retrieve() {
        let temp_dir = std::env::temp_dir();
        let db_path = temp_dir.join("test_eidetic_insert.db");

        // Clean up if exists
        let _ = std::fs::remove_file(&db_path);

        let db = Database::new(db_path.clone()).unwrap();

        // Create a dummy embedding
        let embedding: Vec<f32> = (0..512).map(|i| i as f32 / 512.0).collect();

        // Insert screenshot
        let id = db.insert_screenshot(
            "/tmp/test.png",
            Some("test ocr text"),
            Some("/tmp/test_thumb.png"),
            Some(&embedding),
        ).unwrap();

        assert!(id > 0);

        // Retrieve screenshot
        let screenshot = db.get_screenshot(id).unwrap().unwrap();
        assert_eq!(screenshot.path, "/tmp/test.png");
        assert_eq!(screenshot.ocr_text, Some("test ocr text".to_string()));

        // Clean up
        let _ = std::fs::remove_file(&db_path);
    }

    #[test]
    fn test_vector_search() {
        let temp_dir = std::env::temp_dir();
        let db_path = temp_dir.join("test_eidetic_search.db");

        // Clean up if exists
        let _ = std::fs::remove_file(&db_path);

        let db = Database::new(db_path.clone()).unwrap();

        // Insert test screenshots with different embeddings
        let embedding1: Vec<f32> = (0..512).map(|i| if i < 256 { 1.0 } else { 0.0 }).collect();
        let embedding2: Vec<f32> = (0..512).map(|i| if i < 256 { 0.0 } else { 1.0 }).collect();
        let embedding3: Vec<f32> = (0..512).map(|i| if i < 256 { 0.5 } else { 0.5 }).collect();

        db.insert_screenshot("/tmp/test1.png", None, None, Some(&embedding1)).unwrap();
        db.insert_screenshot("/tmp/test2.png", None, None, Some(&embedding2)).unwrap();
        db.insert_screenshot("/tmp/test3.png", None, None, Some(&embedding3)).unwrap();

        // Search with query similar to embedding1
        let query = embedding1.clone();
        let results = db.search_by_vector(&query, 3).unwrap();

        assert_eq!(results.len(), 3);
        // First result should be most similar (test1.png)
        assert_eq!(results[0].screenshot.path, "/tmp/test1.png");
        assert!(results[0].similarity > 0.9); // Very similar

        // Clean up
        let _ = std::fs::remove_file(&db_path);
    }
}
