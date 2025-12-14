# Architecture Overview

## System Design

Eidetic is built as a desktop application using Tauri v2, combining a React frontend with a Rust backend.

## Components

### Frontend (React + TypeScript)

- **UI Layer**: React components for search interface, results grid, and settings
- **State Management**: React hooks for local state
- **API Integration**: Tauri commands for backend communication

### Backend (Rust)

- **CLIP Module**: Handles AI model inference using ONNX Runtime
- **Database Module**: Manages SQLite database for vector storage
- **Watcher Module**: Monitors file system for new screenshots

## Data Flow

1. **Indexing Flow**
   - File watcher detects new screenshot
   - Image is processed by CLIP image encoder
   - Embedding vector is stored in database

2. **Search Flow**
   - User enters text query
   - Query is processed by CLIP text encoder
   - Vector similarity search finds matching screenshots
   - Results are ranked and returned to UI

## Technology Choices

### Why CLIP?
- Enables semantic understanding of images
- Can match images to natural language descriptions
- Relatively small model size for local inference

### Why ONNX Runtime?
- Cross-platform AI inference
- Optimized for CPU and GPU
- No Python runtime needed

### Why SQLite?
- Local-first data storage
- Built-in full-text search
- Simple vector storage with extensions

## Future Considerations

- GPU acceleration for faster inference
- Multiple model support (different CLIP variants)
- Cloud sync (optional)
- Mobile apps
