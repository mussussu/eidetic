use anyhow::{Context, Result};
use image::GenericImageView;
use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{Emitter, Manager};
use tokio::sync::mpsc;
use tokio::sync::Mutex;
use tokio::task::JoinSet;

use crate::clip::ClipModel;
use crate::db::Database;

/// Get the default screenshots folder (~/Desktop)
///
/// On macOS, screenshots are saved to the Desktop by default.
/// This can be customized in System Preferences > Screenshots.
///
/// On Linux, tries common screenshot locations in order:
/// 1. ~/Pictures/Screenshots
/// 2. ~/Pictures
/// 3. ~/Desktop (fallback)
///
/// TODO: Add support for user-configurable folders
pub fn get_screenshots_folder() -> Result<PathBuf> {
    let home_dir = dirs::home_dir()
        .context("Failed to get home directory")?;

    println!("[Watcher] 🔍 Looking for screenshot folder...");
    println!("[Watcher] Home directory: {:?}", home_dir);

    // Try common screenshot locations in order of preference
    let possible_paths = vec![
        ("Pictures/Screenshots", home_dir.join("Pictures").join("Screenshots")),
        ("Pictures", home_dir.join("Pictures")),
        ("Desktop", home_dir.join("Desktop")),
    ];

    for (name, path) in possible_paths {
        println!("[Watcher] Checking {}: {:?}", name, path);
        if path.exists() {
            println!("[Watcher] ✅ Found screenshot directory: {:?}", path);

            // List first few files for diagnostics
            if let Ok(entries) = std::fs::read_dir(&path) {
                println!("[Watcher] 📝 Sample files in directory:");
                for (i, entry) in entries.enumerate().take(5) {
                    if let Ok(entry) = entry {
                        println!("[Watcher]    {}. {:?}", i + 1, entry.file_name());
                    }
                }
            }

            return Ok(path);
        } else {
            println!("[Watcher] ❌ Does not exist: {:?}", path);
        }
    }

    anyhow::bail!("No screenshot folder found. Tried: Pictures/Screenshots, Pictures, Desktop");
}

/// Check if a file is an image based on its extension
pub fn is_image(path: &Path) -> bool {
    println!("[Watcher] 🔍 Checking if image: {:?}", path);

    // Ignore thumbnail files to prevent infinite loop
    if let Some(filename) = path.file_name() {
        let filename_str = filename.to_string_lossy();
        if filename_str.starts_with("thumb_") {
            println!("[Watcher]    ℹ️  Ignoring thumbnail: {}", filename_str);
            return false;
        }
    }

    if let Some(extension) = path.extension() {
        let ext = extension.to_string_lossy().to_lowercase();
        let is_img = matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp");
        println!("[Watcher]    Extension '{}' is image: {}", ext, is_img);
        return is_img;
    }

    println!("[Watcher]    ❌ No extension found");
    false
}

/// Generate a thumbnail for an image
///
/// # Arguments
/// * `image_path` - Path to the source image
/// * `thumbnail_dir` - Directory to save thumbnails
/// * `max_size` - Maximum width/height for thumbnail (maintains aspect ratio)
///
/// # Returns
/// Path to the generated thumbnail file
pub fn generate_thumbnail(
    image_path: &Path,
    thumbnail_dir: &Path,
    max_size: u32,
) -> Result<PathBuf> {
    println!("[Watcher] Generating thumbnail for: {:?}", image_path);

    // Create thumbnails directory if it doesn't exist
    std::fs::create_dir_all(thumbnail_dir)
        .context("Failed to create thumbnails directory")?;

    // Load the image
    let img = image::open(image_path)
        .context(format!("Failed to open image: {:?}", image_path))?;

    let (width, height) = img.dimensions();
    println!("[Watcher] Original image size: {}x{}", width, height);

    // Calculate thumbnail dimensions (maintain aspect ratio)
    let thumbnail = img.thumbnail(max_size, max_size);
    let (thumb_width, thumb_height) = thumbnail.dimensions();
    println!("[Watcher] Thumbnail size: {}x{}", thumb_width, thumb_height);

    // Generate thumbnail filename
    let filename = image_path
        .file_name()
        .context("Invalid image filename")?;
    let thumb_filename = format!("thumb_{}", filename.to_string_lossy());
    let thumb_path = thumbnail_dir.join(thumb_filename);

    // Save thumbnail
    thumbnail.save(&thumb_path)
        .context(format!("Failed to save thumbnail: {:?}", thumb_path))?;

    println!("[Watcher] Thumbnail saved to: {:?}", thumb_path);
    Ok(thumb_path)
}

/// Extract OCR text from an image
///
/// # Current Implementation
/// Returns a placeholder string. Actual OCR not yet implemented.
///
/// # Future Implementation
/// TODO: Implement OCR using one of:
/// 1. Tesseract OCR (cross-platform, via tesseract-rs crate)
///    - Pros: Works everywhere, mature
///    - Cons: Requires Tesseract installed on system
///
/// 2. macOS Vision Framework (macOS only, via objc crate)
///    - Pros: Native, fast, accurate, no external deps
///    - Cons: macOS-only
///
/// 3. Cloud OCR API (requires internet)
///    - Cons: Violates local-first architecture
///
/// Recommended: Start with macOS Vision Framework for v1, add Tesseract for cross-platform later
fn extract_ocr_text(_image_path: &Path) -> Result<String> {
    // TODO: Implement actual OCR
    // For macOS Vision Framework, use something like:
    // - Load image as NSImage
    // - Create VNRecognizeTextRequest
    // - Use VNImageRequestHandler to process
    // - Extract text from VNRecognizedTextObservation results

    Ok("TODO: OCR text extraction not yet implemented".to_string())
}

/// Process a newly detected screenshot
///
/// This function performs all the heavy lifting:
/// 1. Waits for file to be fully written (debounce)
/// 2. Generates thumbnail
/// 3. Encodes image with CLIP
/// 4. Extracts OCR text
/// 5. Stores in database
/// 6. Emits event to frontend
async fn process_screenshot(
    path: PathBuf,
    db: Arc<Mutex<Database>>,
    clip: Arc<Mutex<ClipModel>>,
    app_handle: tauri::AppHandle,
) -> Result<()> {
    println!("[Watcher] Processing screenshot: {:?}", path);

    // Wait 2 seconds to ensure file is fully written
    // macOS writes screenshots in chunks, so we need to wait
    println!("[Watcher] Waiting 2 seconds for file to be fully written...");
    tokio::time::sleep(Duration::from_secs(2)).await;

    // Verify file still exists and is readable
    if !path.exists() {
        anyhow::bail!("File no longer exists: {:?}", path);
    }

    // Check if already in database (avoid duplicates)
    let path_str = path.to_string_lossy().to_string();
    let db_lock = db.lock().await;
    if db_lock.screenshot_exists(&path_str)? {
        println!("[Watcher] Screenshot already indexed, skipping: {:?}", path);
        drop(db_lock); // Release lock
        return Ok(());
    }
    drop(db_lock); // Release lock before long operations

    // Generate thumbnail
    let app_data_dir = app_handle
        .path()
        .app_data_dir()
        .context("Failed to get app data directory")?;
    let thumbnails_dir = app_data_dir.join("thumbnails");

    let thumbnail_path = generate_thumbnail(&path, &thumbnails_dir, 400)?;
    let thumbnail_path_str = thumbnail_path.to_string_lossy().to_string();

    // Encode image with CLIP
    println!("[Watcher] Encoding image with CLIP...");
    let clip_lock = clip.lock().await;
    let embedding = clip_lock.encode_image(&path_str)
        .context("Failed to encode image with CLIP")?;
    drop(clip_lock); // Release lock

    println!("[Watcher] Generated embedding with {} dimensions", embedding.len());

    // Extract OCR text
    println!("[Watcher] Extracting OCR text...");
    let ocr_text = extract_ocr_text(&path)
        .context("Failed to extract OCR text")?;
    println!("[Watcher] OCR text: {}", ocr_text);

    // Store in database
    #[cfg(debug_assertions)]
    println!("[Watcher] 💾 Storing in database...");
    #[cfg(debug_assertions)]
    println!("[Watcher]    Path: {}", path_str);
    #[cfg(debug_assertions)]
    println!("[Watcher]    Thumbnail: {}", thumbnail_path_str);
    #[cfg(debug_assertions)]
    println!("[Watcher]    Embedding dimensions: {}", embedding.len());

    let db_lock = db.lock().await;
    let screenshot_id = db_lock.insert_screenshot(
        &path_str,
        Some(&ocr_text),
        Some(&thumbnail_path_str),
        Some(&embedding),
    )?;
    drop(db_lock); // Release lock

    #[cfg(debug_assertions)]
    println!("[Watcher] ✅ Screenshot indexed successfully! ID: {}", screenshot_id);
    #[cfg(debug_assertions)]
    println!("[Watcher] 💾 Database INSERT completed for: {}", path_str);

    // Emit event to frontend
    app_handle.emit("screenshot-indexed", screenshot_id)
        .context("Failed to emit screenshot-indexed event")?;

    println!("[Watcher] Event emitted to frontend");

    Ok(())
}

/// Start watching all active folders for new images
///
/// This function sets up file watchers for all folders in the watched_folders table.
/// When a new image is detected in any watched folder, it's added to a
/// processing queue and handled asynchronously.
///
/// # Arguments
/// * `db` - Database instance (wrapped in Arc<Mutex<>>)
/// * `clip` - CLIP model instance (wrapped in Arc<Mutex<>>)
/// * `app_handle` - Tauri application handle for emitting events
///
/// # Behavior
/// - Watches all active folders from the database
/// - Filters for image files only (.png, .jpg, .jpeg, .gif, .webp, .bmp)
/// - Debounces file creation (waits 2 seconds before processing)
/// - Runs asynchronously, processing screenshots in the background
/// - Continues watching other folders if one folder fails
pub async fn start_watching(
    db: Arc<Mutex<Database>>,
    clip: Arc<Mutex<ClipModel>>,
    app_handle: tauri::AppHandle,
) -> Result<()> {
    println!("================================");
    println!("[Watcher] 🚀 STARTING FILE WATCHER");
    println!("================================");

    // Get all active watched folders from database
    let db_lock = db.lock().await;
    let watched_folders = db_lock.get_watched_folders()
        .context("Failed to get watched folders from database")?;
    drop(db_lock);

    let active_folders: Vec<_> = watched_folders
        .into_iter()
        .filter(|f| f.is_active)
        .collect();

    if active_folders.is_empty() {
        eprintln!("[Watcher] ⚠️  No active watched folders found in database");
        return Ok(());
    }

    println!("================================");
    println!("[Watcher] 📊 WATCHER CONFIGURATION");
    println!("[Watcher] Active folders to watch: {}", active_folders.len());
    for (i, folder) in active_folders.iter().enumerate() {
        println!("[Watcher]   {}. {} (id: {})", i + 1, folder.path, folder.id);
        let path = PathBuf::from(&folder.path);
        println!("[Watcher]      Exists: {}", path.exists());
        if path.exists() {
            println!("[Watcher]      Readable: {}", std::fs::read_dir(&path).is_ok());
            if let Ok(entries) = std::fs::read_dir(&path) {
                let count = entries.count();
                println!("[Watcher]      Current file count: {}", count);
            }
        }
    }
    println!("[Watcher] Supported formats: png, jpg, jpeg, gif, webp, bmp");
    println!("================================");

    // Create a channel for file system events
    let (tx, mut rx) = mpsc::channel(100);

    // Debounce map to prevent processing the same file multiple times
    let processed_files = Arc::new(std::sync::Mutex::new(HashMap::<PathBuf, Instant>::new()));
    let processed_files_clone = Arc::clone(&processed_files);

    // Set up file watcher
    let mut watcher = RecommendedWatcher::new(
        move |res: notify::Result<Event>| {
            match res {
                Ok(event) => {
                    println!("[Watcher] 📢 File event detected: {:?}", event.kind);
                    println!("[Watcher]    Paths: {:?}", event.paths);

                    // Log ALL event types for diagnostics
                    match &event.kind {
                        EventKind::Create(_) => {
                            println!("[Watcher]    ✅ This is a CREATE event");
                            for path in &event.paths {
                                if is_image(path) {
                                    // Check if we processed this file in the last 10 seconds
                                    let mut processed = processed_files_clone.lock().unwrap();
                                    if let Some(last_time) = processed.get(path) {
                                        if last_time.elapsed().as_secs() < 10 {
                                            println!("[Watcher]    ⏭️  Skipping recently processed file: {:?}", path);
                                            continue; // Skip, too recent
                                        }
                                    }

                                    println!("[Watcher]    ✅ Confirmed as image, sending to processor");
                                    processed.insert(path.clone(), Instant::now());
                                    drop(processed); // Release lock

                                    // Send to processing queue
                                    if let Err(e) = tx.blocking_send(path.clone()) {
                                        println!("[Watcher]    ❌ Failed to send to queue: {}", e);
                                    } else {
                                        println!("[Watcher]    ✅ Sent to processing queue");
                                    }
                                } else {
                                    println!("[Watcher]    ❌ Not recognized as image");
                                }
                            }
                        }
                        EventKind::Modify(_) => {
                            println!("[Watcher]    ℹ️  MODIFY event (ignored)");
                        }
                        EventKind::Remove(_) => {
                            println!("[Watcher]    ℹ️  REMOVE event (ignored)");
                        }
                        EventKind::Access(_) => {
                            println!("[Watcher]    ℹ️  ACCESS event (ignored)");
                        }
                        _ => {
                            println!("[Watcher]    ℹ️  Other event type (ignored)");
                        }
                    }
                }
                Err(e) => {
                    println!("[Watcher] ❌ Watcher error: {:?}", e);
                }
            }
        },
        Config::default(),
    ).context("Failed to create file watcher")?;

    // Start watching all active folders
    let mut watched_count = 0;
    let mut failed_count = 0;

    for folder in &active_folders {
        let folder_path = PathBuf::from(&folder.path);

        if !folder_path.exists() {
            eprintln!("[Watcher] ⚠️  Folder does not exist: {} (id: {})", folder.path, folder.id);
            failed_count += 1;
            continue;
        }

        match watcher.watch(&folder_path, RecursiveMode::NonRecursive) {
            Ok(_) => {
                println!("[Watcher] ✅ Now watching: {}", folder.path);
                watched_count += 1;
            }
            Err(e) => {
                eprintln!("[Watcher] ❌ Failed to watch folder '{}': {}", folder.path, e);
                failed_count += 1;
            }
        }
    }

    println!("================================");
    println!("[Watcher] ✅ FILE WATCHER IS ACTIVE!");
    println!("[Watcher] 📁 Monitoring {} folders ({} failed)", watched_count, failed_count);
    for folder in &active_folders {
        let folder_path = PathBuf::from(&folder.path);
        if folder_path.exists() {
            println!("[Watcher]    - {}", folder.path);
        }
    }
    println!("[Watcher] 🔍 Watching for: .png, .jpg, .jpeg, .gif, .webp, .bmp");
    println!("[Watcher] 💡 To test: Create or copy an image file into any watched folder");
    println!("[Watcher] 📝 All file system events will be logged below...");
    println!("================================");

    // Process events from the queue
    tokio::spawn(async move {
        // Keep watcher alive by moving it into this task
        let _watcher = watcher;

        // Rate limiting: track last processing time
        let mut last_process_time = Instant::now();

        while let Some(path) = rx.recv().await {
            // Rate limit: ensure at least 1 second between processing
            let elapsed = last_process_time.elapsed();
            if elapsed.as_secs() < 1 {
                let sleep_time = Duration::from_secs(1) - elapsed;
                println!("[Watcher] Rate limiting: sleeping for {:?}", sleep_time);
                tokio::time::sleep(sleep_time).await;
            }
            last_process_time = Instant::now();

            let db_clone = Arc::clone(&db);
            let clip_clone = Arc::clone(&clip);
            let app_handle_clone = app_handle.clone();

            // Spawn a new task for each screenshot to process them in parallel
            tokio::spawn(async move {
                if let Err(e) = process_screenshot(
                    path.clone(),
                    db_clone,
                    clip_clone,
                    app_handle_clone,
                ).await {
                    eprintln!("[Watcher] ❌ Error processing screenshot {:?}: {}", path, e);
                }
            });
        }
    });

    Ok(())
}

/// Index existing screenshots in watched folders
///
/// This function scans watched folders and indexes any images
/// that aren't already in the database. Useful for initial setup or
/// when the app was closed and screenshots were added.
///
/// # Arguments
/// * `db` - Database instance
/// * `clip` - CLIP model instance
/// * `app_handle` - Tauri app handle for emitting events
/// * `folder_path` - Optional specific folder to index. If None, indexes all watched folders.
///
/// # Returns
/// Total number of screenshots indexed across all folders
pub async fn index_existing_screenshots(
    db: Arc<Mutex<Database>>,
    clip: Arc<Mutex<ClipModel>>,
    app_handle: tauri::AppHandle,
    folder_path: Option<String>,
) -> Result<usize> {
    println!("[Watcher] Indexing existing screenshots...");

    let folders_to_index: Vec<String> = if let Some(specific_folder) = folder_path {
        // Index only the specified folder
        println!("[Watcher] Indexing specific folder: {}", specific_folder);
        vec![specific_folder]
    } else {
        // Get all active watched folders from database
        let db_lock = db.lock().await;
        let watched_folders = db_lock.get_watched_folders()
            .context("Failed to get watched folders from database")?;
        drop(db_lock);

        let active_folders: Vec<String> = watched_folders
            .into_iter()
            .filter(|f| f.is_active)
            .map(|f| f.path)
            .collect();

        if active_folders.is_empty() {
            println!("[Watcher] No active watched folders found");
            return Ok(0);
        }

        println!("[Watcher] Indexing {} watched folders", active_folders.len());
        active_folders
    };

    let mut total_indexed = 0;
    let mut total_images = 0;
    let mut tasks = JoinSet::new();

    // Index each folder
    for folder_path in folders_to_index {
        println!("[Watcher] Processing folder: {}", folder_path);
        let folder = PathBuf::from(&folder_path);

        if !folder.exists() {
            eprintln!("[Watcher] ⚠️  Folder does not exist: {}", folder_path);
            continue;
        }

        if !folder.is_dir() {
            eprintln!("[Watcher] ⚠️  Path is not a directory: {}", folder_path);
            continue;
        }

        // Read all files in the folder
        let entries = match std::fs::read_dir(&folder) {
            Ok(e) => e,
            Err(e) => {
                eprintln!("[Watcher] ❌ Failed to read folder '{}': {}", folder_path, e);
                continue;
            }
        };

        let mut folder_indexed = 0;
        let mut folder_images = 0;

        for entry in entries {
            let entry = match entry {
                Ok(e) => e,
                Err(e) => {
                    eprintln!("[Watcher] ⚠️  Error reading directory entry: {}", e);
                    continue;
                }
            };

            let path = entry.path();

            if is_image(&path) {
                folder_images += 1;
                total_images += 1;

                // Check if already indexed
                let path_str = path.to_string_lossy().to_string();
                let db_lock = db.lock().await;
                let exists = db_lock.screenshot_exists(&path_str)?;
                drop(db_lock);

                if !exists {
                    println!("[Watcher] Indexing existing image: {:?}", path);

                    let db_clone = Arc::clone(&db);
                    let clip_clone = Arc::clone(&clip);
                    let app_handle_clone = app_handle.clone();

                    // Add to JoinSet so we can wait for it
                    tasks.spawn(async move {
                        if let Err(e) = process_screenshot(
                            path.clone(),
                            db_clone,
                            clip_clone,
                            app_handle_clone,
                        ).await {
                            eprintln!("[Watcher] ❌ Error indexing existing screenshot {:?}: {}", path, e);
                            return Err(e);
                        }
                        Ok(())
                    });

                    folder_indexed += 1;
                    total_indexed += 1;
                }
            }
        }

        println!("[Watcher] Folder '{}': found {} images, {} need indexing", folder_path, folder_images, folder_indexed);
    }

    // Wait for all indexing tasks to complete
    println!("[Watcher] ⏳ Waiting for {} tasks to complete...", tasks.len());
    let mut completed = 0;
    let mut failed = 0;
    while let Some(result) = tasks.join_next().await {
        match result {
            Ok(Ok(())) => {
                completed += 1;
                if completed % 10 == 0 || completed == total_indexed {
                    println!("[Watcher] Progress: {}/{} screenshots indexed", completed, total_indexed);
                }
            }
            Ok(Err(e)) => {
                failed += 1;
                eprintln!("[Watcher] Task failed: {}", e);
            }
            Err(e) => {
                failed += 1;
                eprintln!("[Watcher] Task panicked: {}", e);
            }
        }
    }

    println!("[Watcher] ✅ Indexing complete! {} succeeded, {} failed", completed, failed);
    println!("[Watcher] Total: found {} images across all folders, {} were indexed", total_images, completed);
    Ok(completed)
}

/// Index all screenshots in a specific folder
///
/// Similar to `index_existing_screenshots`, but for a specific folder path
///
/// # Arguments
/// * `folder_path` - Path to the folder to index
/// * `db` - Database instance
/// * `clip` - CLIP model instance
/// * `app_handle` - Tauri app handle for emitting events
///
/// # Returns
/// Number of screenshots indexed
pub async fn index_folder_screenshots(
    folder_path: &str,
    db: Arc<Mutex<Database>>,
    clip: Arc<Mutex<ClipModel>>,
    app_handle: tauri::AppHandle,
) -> Result<usize> {
    println!("[Watcher] Indexing screenshots in folder: {}", folder_path);

    let folder = std::path::PathBuf::from(folder_path);

    if !folder.exists() {
        anyhow::bail!("Folder does not exist: {}", folder_path);
    }

    if !folder.is_dir() {
        anyhow::bail!("Path is not a directory: {}", folder_path);
    }

    // Read all files in the folder
    let entries = std::fs::read_dir(&folder)
        .context(format!("Failed to read folder: {}", folder_path))?;

    let mut indexed_count = 0;
    let mut total_images = 0;
    let mut tasks = JoinSet::new();

    for entry in entries {
        let entry = entry.context("Failed to read directory entry")?;
        let path = entry.path();

        if is_image(&path) {
            total_images += 1;

            // Check if already indexed
            let path_str = path.to_string_lossy().to_string();
            let db_lock = db.lock().await;
            let exists = db_lock.screenshot_exists(&path_str)?;
            drop(db_lock);

            if !exists {
                println!("[Watcher] Indexing image: {:?}", path);

                let db_clone = Arc::clone(&db);
                let clip_clone = Arc::clone(&clip);
                let app_handle_clone = app_handle.clone();

                // Add to JoinSet so we can wait for it
                tasks.spawn(async move {
                    if let Err(e) = process_screenshot(
                        path.clone(),
                        db_clone,
                        clip_clone,
                        app_handle_clone,
                    ).await {
                        eprintln!("[Watcher] ❌ Error indexing screenshot {:?}: {}", path, e);
                        return Err(e);
                    }
                    Ok(())
                });

                indexed_count += 1;
            }
        }
    }

    // Wait for all indexing tasks to complete
    println!("[Watcher] ⏳ Waiting for {} tasks to complete...", tasks.len());
    let mut completed = 0;
    let mut failed = 0;
    while let Some(result) = tasks.join_next().await {
        match result {
            Ok(Ok(())) => {
                completed += 1;
                if completed % 10 == 0 || completed == indexed_count {
                    println!("[Watcher] Progress: {}/{} screenshots indexed", completed, indexed_count);
                }
            }
            Ok(Err(e)) => {
                failed += 1;
                eprintln!("[Watcher] Task failed: {}", e);
            }
            Err(e) => {
                failed += 1;
                eprintln!("[Watcher] Task panicked: {}", e);
            }
        }
    }

    println!("[Watcher] ✅ Indexing complete! {} succeeded, {} failed", completed, failed);
    println!("[Watcher] Folder '{}': found {} images, {} were indexed", folder_path, total_images, completed);
    Ok(completed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_image() {
        assert!(is_image(Path::new("screenshot.png")));
        assert!(is_image(Path::new("photo.jpg")));
        assert!(is_image(Path::new("image.jpeg")));
        assert!(is_image(Path::new("animation.gif")));
        assert!(is_image(Path::new("graphic.webp")));
        assert!(is_image(Path::new("bitmap.bmp")));

        assert!(!is_image(Path::new("document.pdf")));
        assert!(!is_image(Path::new("video.mp4")));
        assert!(!is_image(Path::new("text.txt")));
        assert!(!is_image(Path::new("archive.zip")));
    }

    #[test]
    fn test_is_image_case_insensitive() {
        assert!(is_image(Path::new("screenshot.PNG")));
        assert!(is_image(Path::new("photo.JPG")));
        assert!(is_image(Path::new("image.JPEG")));
    }

    #[test]
    fn test_get_screenshots_folder() {
        let result = get_screenshots_folder();
        // Should either succeed or fail with a clear error
        match result {
            Ok(path) => {
                assert!(path.ends_with("Desktop"));
            }
            Err(e) => {
                // Error is acceptable if Desktop doesn't exist
                println!("Expected error: {}", e);
            }
        }
    }

    #[test]
    fn test_generate_thumbnail() {
        // Create a temporary test image
        let temp_dir = std::env::temp_dir();
        let img_path = temp_dir.join("test_watcher_image.png");
        let thumb_dir = temp_dir.join("test_thumbnails");

        // Create a simple 400x400 test image
        let img = image::RgbImage::from_fn(400, 400, |x, y| {
            image::Rgb([
                (x % 256) as u8,
                (y % 256) as u8,
                ((x + y) % 256) as u8,
            ])
        });
        img.save(&img_path).unwrap();

        // Generate thumbnail
        let thumb_path = generate_thumbnail(&img_path, &thumb_dir, 200).unwrap();

        // Verify thumbnail exists
        assert!(thumb_path.exists());

        // Verify thumbnail size
        let thumb_img = image::open(&thumb_path).unwrap();
        let (width, height) = thumb_img.dimensions();
        assert!(width <= 200 && height <= 200);

        // Clean up
        let _ = std::fs::remove_file(&img_path);
        let _ = std::fs::remove_dir_all(&thumb_dir);
    }

    #[test]
    fn test_generate_thumbnail_maintains_aspect_ratio() {
        // Create a temporary test image (800x400 - 2:1 ratio)
        let temp_dir = std::env::temp_dir();
        let img_path = temp_dir.join("test_aspect_ratio.png");
        let thumb_dir = temp_dir.join("test_thumbnails_aspect");

        let img = image::RgbImage::from_fn(800, 400, |_, _| {
            image::Rgb([100u8, 150u8, 200u8])
        });
        img.save(&img_path).unwrap();

        // Generate 200x200 max thumbnail
        let thumb_path = generate_thumbnail(&img_path, &thumb_dir, 200).unwrap();

        // Verify aspect ratio is maintained (should be 200x100)
        let thumb_img = image::open(&thumb_path).unwrap();
        let (width, height) = thumb_img.dimensions();
        assert_eq!(width, 200);
        assert_eq!(height, 100);

        // Clean up
        let _ = std::fs::remove_file(&img_path);
        let _ = std::fs::remove_dir_all(&thumb_dir);
    }
}
