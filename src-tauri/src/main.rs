// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod clip;
mod db;
mod watcher;

use anyhow::{Context, Result};
use clip::ClipModel;
use db::{Database, Screenshot, SearchResult, Stats, WatchedFolder};
use std::sync::Arc;
use tauri::{Emitter, Listener, Manager};
use tokio::sync::Mutex;

/// Application state shared across Tauri commands
///
/// This struct holds references to core services (database, CLIP model)
/// that need to be accessed from multiple command handlers.
///
/// Uses Arc<Mutex<>> for thread-safe shared access.
#[derive(Clone)]
struct AppState {
    /// Database instance for storing and searching screenshots
    db: Arc<Mutex<Database>>,
    /// CLIP model for encoding images and text into embeddings
    clip_model: Arc<Mutex<ClipModel>>,
}

// ============================================================================
// Tauri Command Handlers
// ============================================================================

/// Search screenshots using semantic similarity
///
/// # Arguments
/// * `query` - Natural language search query (e.g., "screenshot with code")
/// * `limit` - Optional maximum number of results to return (defaults to 100)
/// * `state` - Application state containing database and CLIP model
///
/// # Returns
/// Vector of search results sorted by relevance (highest similarity first)
///
/// # Example Frontend Usage
/// ```typescript
/// // Search with default limit (100)
/// const results = await invoke<SearchResult[]>('search_screenshots', {
///   query: 'screenshot with terminal'
/// });
///
/// // Search with custom limit
/// const results = await invoke<SearchResult[]>('search_screenshots', {
///   query: 'screenshot with terminal',
///   limit: 50
/// });
/// ```
#[tauri::command]
async fn search_screenshots(
    query: String,
    limit: Option<usize>,
    state: tauri::State<'_, AppState>,
) -> Result<Vec<SearchResult>, String> {
    let result_limit = limit.unwrap_or(100);
    println!(
        "[Command] search_screenshots called with query: \"{}\", limit: {}",
        query, result_limit
    );

    if query.trim().is_empty() {
        return Err("Search query cannot be empty".to_string());
    }

    // Encode the query text using CLIP
    let clip_lock = state.clip_model.lock().await;
    let query_embedding = clip_lock
        .encode_text(&query)
        .map_err(|e| format!("Failed to encode query: {}", e))?;
    drop(clip_lock); // Release lock

    println!("[Command] Query encoded to {}-dim vector", query_embedding.len());

    // Search database using cosine similarity
    let db_lock = state.db.lock().await;
    let results = db_lock
        .search_by_vector(&query_embedding, result_limit)
        .map_err(|e| format!("Database search failed: {}", e))?;
    drop(db_lock); // Release lock

    println!("[Command] Found {} results", results.len());

    Ok(results)
}

/// Get the most recent screenshots
///
/// # Arguments
/// * `limit` - Maximum number of screenshots to return
/// * `state` - Application state
///
/// # Returns
/// Vector of screenshots sorted by timestamp (newest first)
#[tauri::command]
async fn get_recent_screenshots(
    limit: usize,
    state: tauri::State<'_, AppState>,
) -> Result<Vec<Screenshot>, String> {
    println!("[Command] get_recent_screenshots called with limit: {}", limit);

    let db_lock = state.db.lock().await;
    let screenshots = db_lock
        .get_recent(limit)
        .map_err(|e| format!("Failed to get recent screenshots: {}", e))?;
    drop(db_lock);

    println!("[Command] Returning {} screenshots", screenshots.len());

    Ok(screenshots)
}

/// Get database statistics
///
/// # Returns
/// Stats object containing total count, size, and date range
#[tauri::command]
async fn get_stats(state: tauri::State<'_, AppState>) -> Result<Stats, String> {
    println!("[Command] get_stats called");

    let db_lock = state.db.lock().await;
    let stats = db_lock
        .get_stats()
        .map_err(|e| format!("Failed to get stats: {}", e))?;
    drop(db_lock);

    println!(
        "[Command] Stats: {} screenshots, {:.2} MB",
        stats.total_screenshots, stats.total_size_mb
    );

    Ok(stats)
}

/// Delete a screenshot by ID
///
/// # Arguments
/// * `id` - Screenshot ID to delete
/// * `state` - Application state
#[tauri::command]
async fn delete_screenshot(
    id: i64,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    println!("[Command] delete_screenshot called with id: {}", id);

    let db_lock = state.db.lock().await;
    db_lock
        .delete_screenshot(id)
        .map_err(|e| format!("Failed to delete screenshot: {}", e))?;
    drop(db_lock);

    println!("[Command] Screenshot {} deleted successfully", id);

    Ok(())
}

/// Get a single screenshot by ID
///
/// # Arguments
/// * `id` - Screenshot ID
/// * `state` - Application state
///
/// # Returns
/// Screenshot object if found, None if not found
#[tauri::command]
async fn get_screenshot(
    id: i64,
    state: tauri::State<'_, AppState>,
) -> Result<Option<Screenshot>, String> {
    println!("[Command] get_screenshot called with id: {}", id);

    let db_lock = state.db.lock().await;
    let screenshot = db_lock
        .get_screenshot(id)
        .map_err(|e| format!("Failed to get screenshot: {}", e))?;
    drop(db_lock);

    Ok(screenshot)
}

/// Read an image file and return it as a base64 data URL
///
/// This is a workaround for asset protocol issues on Linux
///
/// # Arguments
/// * `path` - Absolute path to the image file
///
/// # Returns
/// Base64 data URL (e.g., "data:image/png;base64,...")
#[tauri::command]
async fn read_image_as_data_url(path: String) -> Result<String, String> {
    use std::fs;
    use base64::{Engine as _, engine::general_purpose};

    // Read the file
    let bytes = fs::read(&path)
        .map_err(|e| format!("Failed to read image file {}: {}", path, e))?;

    // Determine MIME type from extension
    let mime_type = if path.ends_with(".png") {
        "image/png"
    } else if path.ends_with(".jpg") || path.ends_with(".jpeg") {
        "image/jpeg"
    } else if path.ends_with(".gif") {
        "image/gif"
    } else if path.ends_with(".webp") {
        "image/webp"
    } else {
        "image/png" // default
    };

    // Encode to base64
    let base64_data = general_purpose::STANDARD.encode(&bytes);

    // Return as data URL
    Ok(format!("data:{};base64,{}", mime_type, base64_data))
}

/// Trigger manual indexing of existing screenshots
///
/// This scans the Desktop folder and indexes any screenshots
/// that aren't already in the database.
///
/// # Returns
/// Number of screenshots indexed
#[tauri::command]
async fn index_existing_screenshots(
    state: tauri::State<'_, AppState>,
    app_handle: tauri::AppHandle,
) -> Result<usize, String> {
    println!("[Command] index_existing_screenshots called");

    let count = watcher::index_existing_screenshots(
        Arc::clone(&state.db),
        Arc::clone(&state.clip_model),
        app_handle,
        None, // Index all watched folders
    )
    .await
    .map_err(|e| format!("Failed to index existing screenshots: {}", e))?;

    println!("[Command] Indexed {} screenshots", count);

    Ok(count)
}

/// Re-index all screenshots with real CLIP embeddings
///
/// This command re-encodes all existing screenshots using the real CLIP model,
/// replacing any dummy embeddings with actual AI-generated vectors.
///
/// # Returns
/// Message indicating how many screenshots were re-indexed
#[tauri::command]
async fn reindex_with_clip(state: tauri::State<'_, AppState>) -> Result<String, String> {
    println!("[Command] reindex_with_clip starting...");

    // Get all screenshots from database
    let db_lock = state.db.lock().await;
    let all_screenshots = db_lock
        .get_recent(10000) // Get all
        .map_err(|e| format!("Failed to get screenshots: {}", e))?;
    drop(db_lock);

    let total_count = all_screenshots.len();
    println!("[Command] Found {} total screenshots", total_count);

    let clip_lock = state.clip_model.lock().await;
    let mut updated = 0;
    let mut failed = 0;

    for screenshot in all_screenshots {
        println!("[Command] Re-indexing screenshot {}: {}", screenshot.id, screenshot.path);

        // Use thumbnail if available, otherwise original path
        let image_path = screenshot.thumbnail_path.as_ref().unwrap_or(&screenshot.path);

        match clip_lock.encode_image(image_path) {
            Ok(embedding) => {
                // Update database with new embedding
                let db_lock = state.db.lock().await;
                match db_lock.update_embedding(screenshot.id, &embedding) {
                    Ok(_) => {
                        updated += 1;
                        if updated % 10 == 0 {
                            println!("[reindex_with_clip] Progress: {}/{} screenshots re-indexed", updated, total_count);
                        }
                    }
                    Err(e) => {
                        eprintln!("[reindex_with_clip] ❌ Failed to update embedding for {}: {}", screenshot.id, e);
                        failed += 1;
                    }
                }
                drop(db_lock);
            }
            Err(e) => {
                eprintln!("[reindex_with_clip] ❌ Failed to encode {}: {}", image_path, e);
                failed += 1;
            }
        }
    }

    drop(clip_lock);

    let message = format!("✅ Re-indexed {} screenshots with AI embeddings ({} failed)", updated, failed);
    println!("[Command] {}", message);
    Ok(message)
}

/// Add a new folder to watch
///
/// Opens a folder picker dialog and adds the selected folder to the watch list.
/// After adding the folder, it automatically indexes any existing screenshots in that folder.
///
/// # Returns
/// Success message with the folder path and number of screenshots indexed
#[tauri::command]
async fn add_watched_folder(
    state: tauri::State<'_, AppState>,
    app_handle: tauri::AppHandle,
) -> Result<String, String> {
    println!("[Command] add_watched_folder called");

    // Open folder picker dialog
    use tauri_plugin_dialog::DialogExt;

    let folder = app_handle
        .dialog()
        .file()
        .blocking_pick_folder();

    if let Some(folder_path) = folder {
        let path_str = folder_path.to_string();
        println!("[Command] Selected folder: {}", path_str);

        // Add folder to database
        let db_lock = state.db.lock().await;
        db_lock
            .add_watched_folder(path_str.clone())
            .map_err(|e| format!("Failed to add watched folder: {}", e))?;
        drop(db_lock);

        println!("[Command] Folder added to watch list, now indexing existing screenshots...");

        // Index existing screenshots in the new folder
        let count = watcher::index_folder_screenshots(
            &path_str,
            Arc::clone(&state.db),
            Arc::clone(&state.clip_model),
            app_handle,
        )
        .await
        .map_err(|e| format!("Failed to index screenshots in folder: {}", e))?;

        let message = format!(
            "✅ Added folder to watch list and indexed {} screenshots: {}",
            count, path_str
        );
        println!("[Command] {}", message);
        Ok(message)
    } else {
        Err("No folder selected".to_string())
    }
}

/// Get all watched folders
///
/// # Returns
/// Vector of all watched folders (both active and inactive)
#[tauri::command]
async fn get_watched_folders(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<WatchedFolder>, String> {
    println!("[Command] get_watched_folders called");

    let db_lock = state.db.lock().await;
    let folders = db_lock
        .get_watched_folders()
        .map_err(|e| format!("Failed to get watched folders: {}", e))?;
    drop(db_lock);

    println!("[Command] Found {} watched folders", folders.len());

    Ok(folders)
}

/// Remove a watched folder
///
/// # Arguments
/// * `id` - Watched folder ID to remove
///
/// # Returns
/// Success message indicating the folder was removed
#[tauri::command]
async fn remove_watched_folder(
    id: i64,
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    println!("[Command] remove_watched_folder called with id: {}", id);

    let db_lock = state.db.lock().await;
    db_lock
        .remove_watched_folder(id)
        .map_err(|e| format!("Failed to remove watched folder: {}", e))?;
    drop(db_lock);

    let message = format!("✅ Removed watched folder (id: {})", id);
    println!("[Command] {}", message);

    Ok(message)
}

// ============================================================================
// Application Initialization
// ============================================================================

/// Initialize the database
///
/// Creates the database in the app's data directory
fn init_database(app_handle: &tauri::AppHandle) -> Result<Database> {
    println!("[Init] Initializing database...");

    let app_data_dir = app_handle
        .path()
        .app_data_dir()
        .context("Failed to get app data directory")?;

    println!("[Init] App data directory: {:?}", app_data_dir);

    let db_path = app_data_dir.join("screenshots.db");
    println!("[Init] Database path: {:?}", db_path);

    let db = Database::new(db_path).context("Failed to create database")?;

    println!("[Init] ✅ Database initialized successfully");

    Ok(db)
}

/// Initialize the CLIP model
///
/// Attempts to load ONNX models from the app's resource directory
fn init_clip_model(app_handle: &tauri::AppHandle) -> Result<ClipModel> {
    println!("[Init] Initializing CLIP model...");

    // Try multiple locations for the models directory
    let mut models_path_str: Option<String> = None;

    // 1. Try app's resource directory (production)
    if let Ok(resource_dir) = app_handle.path().resource_dir() {
        let models_dir = resource_dir.join("models");
        println!("[Init] Checking resource dir: {:?}", models_dir);
        if models_dir.exists() {
            models_path_str = models_dir.to_str().map(|s| s.to_string());
            println!("[Init] ✓ Found models in resource dir");
        }
    }

    // 2. Try source directory (development mode)
    if models_path_str.is_none() {
        // In dev mode, look for src-tauri/models relative to the current executable
        let dev_models = std::path::PathBuf::from("src-tauri/models");
        println!("[Init] Checking dev dir: {:?}", dev_models);
        if dev_models.exists() {
            models_path_str = dev_models.to_str().map(|s| s.to_string());
            println!("[Init] ✓ Found models in dev dir (src-tauri/models)");
        }
    }

    // 3. Try absolute path as fallback
    if models_path_str.is_none() {
        let abs_models = std::env::current_dir()
            .ok()
            .map(|p| p.join("src-tauri/models"));
        if let Some(ref path) = abs_models {
            println!("[Init] Checking absolute path: {:?}", path);
            if path.exists() {
                models_path_str = path.to_str().map(|s| s.to_string());
                println!("[Init] ✓ Found models at: {:?}", path);
            }
        }
    }

    let clip = ClipModel::new(models_path_str.as_deref()).context("Failed to create CLIP model")?;

    if clip.is_initialized() {
        println!("[Init] ✅ CLIP model loaded successfully");
    } else {
        println!("[Init] ⚠️  CLIP model not initialized - ONNX models not found");
        println!("[Init] Tried locations:");
        println!("[Init]   - Resource dir: {:?}", app_handle.path().resource_dir().ok().map(|p| p.join("models")));
        println!("[Init]   - Dev dir: src-tauri/models");
        println!("[Init]   - Current dir: {:?}", std::env::current_dir().ok().map(|p| p.join("src-tauri/models")));
    }

    Ok(clip)
}

/// Start the background file watcher
///
/// This spawns an async task that monitors all active watched folders
/// for new screenshots and indexes them automatically.
fn start_background_watcher(state: AppState, app_handle: tauri::AppHandle) {
    println!("[Init] Starting background file watcher...");

    tauri::async_runtime::spawn(async move {
        if let Err(e) = watcher::start_watching(
            Arc::clone(&state.db),
            Arc::clone(&state.clip_model),
            app_handle.clone(),
        )
        .await
        {
            eprintln!("[Init] ❌ File watcher error: {}", e);
        }
    });

    println!("[Init] ✅ Background file watcher started");
}

/// Setup global keyboard shortcut
///
/// Registers Cmd+Shift+E to open the search window
fn setup_global_shortcut(app_handle: &tauri::AppHandle) -> Result<()> {
    println!("[Init] Setting up global keyboard shortcut...");

    // The shortcut is configured in tauri.conf.json
    // We can listen for the event here if needed
    let app_handle_clone = app_handle.clone();
    app_handle.listen("shortcut-triggered", move |_event| {
        println!("[Shortcut] Cmd+Shift+E pressed");

        // Show/focus the main window
        if let Some(window) = app_handle_clone.get_webview_window("main") {
            let _ = window.show();
            let _ = window.set_focus();
            let _ = window.emit("focus-search", ());
        }
    });

    println!("[Init] ✅ Global shortcut configured (Cmd+Shift+E)");

    Ok(())
}

// ============================================================================
// Main Entry Point
// ============================================================================

fn main() {
    println!("=================================================");
    println!("  Eidetic - Photographic Memory for Screenshots");
    println!("=================================================");
    println!();

    tauri::Builder::default()
        // Register plugins
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        // Setup hook - runs before the app starts
        .setup(|app| {
            println!("[Setup] Initializing Eidetic...");

            // Initialize database
            let db = init_database(app.handle())
                .context("Database initialization failed")?;

            // Initialize CLIP model
            let clip_model = init_clip_model(app.handle())
                .context("CLIP model initialization failed")?;

            // Create application state
            let state = AppState {
                db: Arc::new(Mutex::new(db)),
                clip_model: Arc::new(Mutex::new(clip_model)),
            };

            // Register state with Tauri
            app.manage(state.clone());

            // Setup global shortcut handler
            setup_global_shortcut(app.handle())
                .context("Failed to setup global shortcut")?;

            // Start background file watcher
            start_background_watcher(state.clone(), app.handle().clone());

            // Index existing screenshots on startup
            let state_clone = state.clone();
            let app_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                println!("[Setup] Indexing existing screenshots...");
                match watcher::index_existing_screenshots(
                    Arc::clone(&state_clone.db),
                    Arc::clone(&state_clone.clip_model),
                    app_handle,
                    None, // Index all watched folders
                )
                .await
                {
                    Ok(count) => {
                        println!("[Setup] ✅ Indexed {} existing screenshots", count);
                    }
                    Err(e) => {
                        eprintln!("[Setup] ⚠️  Error indexing existing screenshots: {}", e);
                    }
                }
            });

            println!("[Setup] ✅ Eidetic initialized successfully!");
            println!();

            Ok(())
        })
        // Register command handlers
        .invoke_handler(tauri::generate_handler![
            search_screenshots,
            get_recent_screenshots,
            get_stats,
            delete_screenshot,
            get_screenshot,
            index_existing_screenshots,
            read_image_as_data_url,
            reindex_with_clip,
            add_watched_folder,
            get_watched_folders,
            remove_watched_folder,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
