# Eidetic - Development Guide

> Photographic memory for your screenshots - A local-first AI-powered screenshot search engine

## Quick Start

### Prerequisites

- **Node.js** 18+ and npm
- **Rust** 1.70+ (install via [rustup](https://rustup.rs/))
- **Tauri CLI** (installed automatically via npm)
- **macOS** 10.15+ (current platform target)

### Installation

```bash
# Install dependencies
npm install

# Run in development mode
npm run dev

# Or use the full command
npm run tauri dev
```

### Building for Production

```bash
# Build optimized release
npm run build

# Or use the full command
npm run tauri build
```

The built app will be in `src-tauri/target/release/bundle/`:
- **DMG**: `dmg/Eidetic_0.1.0_aarch64.dmg` (or x64)
- **App Bundle**: `macos/Eidetic.app`

---

## Project Architecture

### High-Level Overview

```
┌─────────────────────────────────────────────────────┐
│                React Frontend (TypeScript)           │
│  • SearchBar (Cmd+Shift+E)                          │
│  • MasonryGrid (Pinterest-style layout)             │
│  • Stats (Real-time dashboard)                      │
└─────────────────────────────────────────────────────┘
                         ↕ Tauri IPC
┌─────────────────────────────────────────────────────┐
│                 Rust Backend (Tauri v2)              │
│  • Database (SQLite with vector embeddings)         │
│  • CLIP Model (Image/Text → 512-dim vectors)        │
│  • File Watcher (Auto-index screenshots)            │
└─────────────────────────────────────────────────────┘
                         ↕
              ┌──────────────────────┐
              │   ~/Desktop/*.png    │
              │   (Screenshot folder) │
              └──────────────────────┘
```

### Directory Structure

```
vscreenshot/
├── src/                    # React frontend
│   ├── components/         # React components
│   │   ├── SearchBar.tsx   # Spotlight-style search
│   │   ├── MasonryGrid.tsx # Screenshot grid
│   │   └── Stats.tsx       # Statistics dashboard
│   ├── types/              # TypeScript types
│   │   └── index.ts        # Interfaces + utilities
│   ├── App.tsx             # Main app component
│   └── index.css           # Tailwind v4 styles
├── src-tauri/              # Rust backend
│   ├── src/
│   │   ├── main.rs         # Tauri app entry point
│   │   ├── db.rs           # SQLite database module
│   │   ├── clip.rs         # CLIP AI model (placeholder)
│   │   └── watcher.rs      # File system watcher
│   ├── Cargo.toml          # Rust dependencies
│   └── tauri.conf.json     # Tauri configuration
├── package.json            # Node dependencies
└── tailwind.config.js      # Tailwind CSS config
```

---

## Core Modules

### 1. Database (`src-tauri/src/db.rs`)

**Purpose:** Store screenshot metadata and vector embeddings

**Key Functions:**
- `new()` - Initialize SQLite database
- `insert_screenshot()` - Store screenshot with embedding
- `search_by_vector()` - Cosine similarity search
- `get_recent()` - Fetch recent screenshots
- `get_stats()` - Database statistics

**Schema:**
```sql
CREATE TABLE images (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  path TEXT NOT NULL UNIQUE,
  timestamp INTEGER NOT NULL,
  ocr_text TEXT,
  thumbnail_path TEXT,
  embedding BLOB  -- 512-dim float32 vector
);
```

**Current Limitation:** Basic O(n) cosine similarity. Migrate to `sqlite-vec` for production (HNSW indexing).

### 2. CLIP Model (`src-tauri/src/clip.rs`)

**Purpose:** Encode images and text into semantic vectors

**Key Functions:**
- `new()` - Load ONNX models (currently placeholder)
- `encode_image()` - Image → 512-dim vector
- `encode_text()` - Text → 512-dim vector

**Current Status:** ⚠️ Returns dummy vectors (all 0.1)

**To integrate real CLIP:**

1. Download ONNX models:
   ```bash
   # Create models directory
   mkdir -p src-tauri/models

   # Download ViT-B/32 CLIP models (recommended)
   # Option 1: From ONNX Model Zoo
   wget https://github.com/onnx/models/raw/main/vision/body_analysis/emotion_ferplus/model/emotion-ferplus-8.onnx

   # Option 2: Convert from PyTorch
   # See: https://github.com/openai/CLIP
   # Use onnx export: torch.onnx.export(...)
   ```

2. Add ONNX Runtime dependency to `Cargo.toml`:
   ```toml
   [dependencies]
   ort = "2"  # ONNX Runtime
   ndarray = "0.15"  # Array operations
   tokenizers = "0.15"  # Text tokenization
   ```

3. Update `clip.rs` implementation:
   - Load models in `new()`
   - Preprocess images (resize 224x224, normalize)
   - Tokenize text (BPE, 77 tokens max)
   - Run inference
   - Extract embeddings

**Recommended Model:** OpenAI CLIP ViT-B/32
- **Quality:** Good balance
- **Speed:** ~50ms per image
- **Size:** ~350MB (image) + ~150MB (text)

### 3. File Watcher (`src-tauri/src/watcher.rs`)

**Purpose:** Auto-index screenshots from Desktop

**Pipeline:**
1. Detect new `.png/.jpg/.jpeg` files
2. Wait 2 seconds (debounce for file write)
3. Generate thumbnail (400x400)
4. Encode with CLIP
5. Extract OCR text (placeholder)
6. Store in database
7. Emit `screenshot-indexed` event to frontend

**Current Limitations:**
- Only watches `~/Desktop` (hardcoded)
- OCR not implemented (returns placeholder)

### 4. Tauri Commands (`src-tauri/src/main.rs`)

**Exposed to Frontend:**

| Command | Parameters | Returns | Description |
|---------|-----------|---------|-------------|
| `search_screenshots` | `query: String` | `SearchResult[]` | Semantic search |
| `get_recent_screenshots` | `limit: usize` | `Screenshot[]` | Recent by timestamp |
| `get_stats` | - | `Stats` | Database statistics |
| `delete_screenshot` | `id: i64` | - | Remove from index |
| `get_screenshot` | `id: i64` | `Screenshot?` | Get by ID |
| `index_existing_screenshots` | - | `usize` | Manual batch index |

---

## Frontend Components

### SearchBar (`src/components/SearchBar.tsx`)

**Features:**
- Spotlight-inspired design (frosted glass, centered modal)
- Opens with `Cmd+Shift+E` (global shortcut)
- Alternative `Cmd+K` shortcut
- 300ms debounced search
- Loading state with spinner
- Error handling

**Integration:**
```tsx
<SearchBar
  onSearch={(results) => setSearchResults(results)}
  onClose={() => setIsSearching(false)}
/>
```

### MasonryGrid (`src/components/MasonryGrid.tsx`)

**Features:**
- 3-column responsive layout (Pinterest-style)
- Lazy-loaded images with error handling
- Hover effects (scale, gradient overlay)
- Full-screen preview modal
- Delete functionality

**Integration:**
```tsx
<MasonryGrid
  screenshots={displayedScreenshots}
  onDelete={(id) => handleDelete(id)}
/>
```

### Stats (`src/components/Stats.tsx`)

**Features:**
- Real-time statistics cards
- Auto-updates on `screenshot-indexed` event
- Loading skeletons
- Responsive 3-column grid

**Metrics:**
- Total screenshots indexed
- Date range (oldest → newest)
- Total storage size

---

## Development Workflow

### Running in Dev Mode

```bash
npm run dev
```

This will:
1. Start Vite dev server (frontend) on `http://localhost:1420`
2. Compile Rust backend
3. Launch Tauri window with hot reload

**Features:**
- Frontend hot reload (instant)
- Rust recompiles on save
- DevTools available (Ctrl+Shift+I)

### Debugging

**Rust Backend:**
```rust
println!("[Module] Debug message: {}", value);
```
Output appears in terminal.

**TypeScript Frontend:**
```typescript
console.log('[Component] Debug:', data);
```
Output appears in DevTools console.

**Tauri Events:**
```bash
# Watch all events
# Open DevTools and filter console for [Tauri]
```

### Testing

**Manual Testing Workflow:**
1. Place test screenshots in `~/Desktop`
2. Run `npm run dev`
3. Verify screenshots appear in grid
4. Test search: `Cmd+Shift+E` → type query
5. Check stats update in real-time

**Future: Unit Tests**
```bash
# Rust tests
cd src-tauri
cargo test

# Frontend tests (to be added)
npm test
```

---

## Adding ONNX Models

### Step-by-Step Guide

#### 1. Obtain ONNX Models

**Option A: Pre-converted Models**
```bash
# Download from Hugging Face or ONNX Model Zoo
# Example: https://huggingface.co/models?library=onnx
```

**Option B: Convert from PyTorch**
```python
import torch
from transformers import CLIPModel

# Load PyTorch model
model = CLIPModel.from_pretrained("openai/clip-vit-base-patch32")

# Export to ONNX
dummy_input = torch.randn(1, 3, 224, 224)
torch.onnx.export(
    model.vision_model,
    dummy_input,
    "clip-image.onnx",
    input_names=["pixel_values"],
    output_names=["image_embeds"],
    dynamic_axes={"pixel_values": {0: "batch"}}
)
```

#### 2. Place Models in Project

```bash
mkdir -p src-tauri/models
mv clip-image.onnx src-tauri/models/
mv clip-text.onnx src-tauri/models/
```

#### 3. Update Rust Dependencies

Edit `src-tauri/Cargo.toml`:
```toml
[dependencies]
ort = "2.0"
ndarray = "0.15"
tokenizers = "0.15"
```

#### 4. Implement CLIP Encoding

Update `src-tauri/src/clip.rs`:
```rust
use ort::{Environment, SessionBuilder, Value};

pub fn encode_image(&self, image_path: &str) -> Result<Vec<f32>> {
    // Load and preprocess image
    let img = image::open(image_path)?;
    let preprocessed = preprocess_image(&img)?;

    // Run inference
    let input = vec![Value::from_array(session.allocator(), &preprocessed)?];
    let outputs = self.session.run(input)?;

    // Extract embedding
    let embedding = outputs[0].try_extract::<f32>()?.view().to_owned();
    Ok(embedding.to_vec())
}
```

#### 5. Test

```bash
cargo build
npm run dev
# Take a screenshot, verify it's indexed
# Search with a query, verify results
```

---

## Configuration

### Tauri Config (`src-tauri/tauri.conf.json`)

**Key Settings:**
```json
{
  "identifier": "com.contextual.screenshot",
  "productName": "Eidetic",
  "version": "0.1.0",
  "plugins": {
    "globalShortcut": {
      "shortcuts": {
        "openSearch": "Cmd+Shift+E"
      }
    }
  }
}
```

**To change screenshot folder:**
1. Edit `src-tauri/src/watcher.rs`
2. Update `get_screenshots_folder()` function
3. Later: Add settings UI

### Environment Variables

Create `.env` (optional):
```bash
# Log level
RUST_LOG=debug

# Custom screenshot folder
SCREENSHOT_FOLDER=~/Pictures/Screenshots
```

---

## Optimization

### Binary Size

Current: ~10MB (Rust) + ~5MB (frontend)

**Reduce size:**
```toml
# src-tauri/Cargo.toml
[profile.release]
opt-level = "z"  # Optimize for size
lto = true       # Link-time optimization
codegen-units = 1
strip = true     # Remove debug symbols
```

### Performance

**Database:**
- Migrate to `sqlite-vec` for HNSW indexing
- Current: O(n) search
- With HNSW: O(log n) search

**CLIP:**
- Use quantized INT8 models (3x smaller, 2x faster)
- Batch processing for initial indexing

---

## Troubleshooting

### App Won't Start

**Check:**
```bash
# Verify Rust installation
rustc --version

# Verify Node installation
node --version

# Clean and rebuild
rm -rf node_modules src-tauri/target
npm install
npm run dev
```

### Screenshots Not Indexing

**Debug:**
1. Check terminal for `[Watcher]` logs
2. Verify Desktop folder exists: `ls ~/Desktop`
3. Check file permissions
4. Look for errors in `[Watcher]` output

### Search Returns No Results

**Check:**
1. Are screenshots indexed? (check Stats component)
2. Is CLIP model loaded? (look for `[CLIP]` logs)
3. Are embeddings being stored? (check database)

**Verify database:**
```bash
sqlite3 ~/Library/Application\ Support/com.contextual.screenshot/screenshots.db
> SELECT COUNT(*) FROM images WHERE embedding IS NOT NULL;
```

---

## Resources

### Documentation
- [Tauri v2 Docs](https://tauri.app/)
- [CLIP Paper](https://arxiv.org/abs/2103.00020)
- [ONNX Runtime](https://onnxruntime.ai/)
- [React Docs](https://react.dev/)
- [Tailwind CSS v4](https://tailwindcss.com/)

### Tools
- [Rust Playground](https://play.rust-lang.org/)
- [TypeScript Playground](https://www.typescriptlang.org/play)
- [ONNX Model Zoo](https://github.com/onnx/models)

### Community
- [Tauri Discord](https://discord.gg/tauri)
- [Rust Forums](https://users.rust-lang.org/)

---

**Last Updated:** 2025-12-11
**Version:** 0.1.0
**Status:** ✅ Core features complete, ready for CLIP integration
