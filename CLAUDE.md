# Eidetic - AI Assistant Context File

> **Photographic memory for your screenshots**

This file provides comprehensive context for AI assistants (like Claude) working on the Eidetic project.

---

## 📋 Project Overview

**Project Name:** Eidetic

**One-Line Description:** A local-first screenshot search engine with photographic memory - search by "vibe" instead of keywords.

**Name Meaning:** "Eidetic memory" (pronounced eye-DET-ik) refers to photographic memory—the ability to recall images with exceptional precision and detail. This perfectly captures the app's core capability: helping users find exactly the screenshot they're thinking of through AI-powered semantic search.

**Tech Stack:**
- **Frontend:** React 19 + TypeScript, Vite, Tailwind CSS v4
- **Backend:** Rust (Tauri v2)
- **Database:** SQLite with BLOB storage for embeddings
- **AI Model:** CLIP (Contrastive Language-Image Pre-training) via ONNX Runtime
- **UI Components:** cmdk (command palette), lucide-react (icons), react-masonry-css (grid)

**Key Selling Points:**
- 🔒 **100% Local & Private** - All processing on-device, no cloud/API calls
- 🚀 **~10MB Binary** - Lightweight, no bloat
- 🧠 **Semantic Search** - Find images by describing them naturally
- 🌟 **Open Source** - MIT licensed
- ⚡ **Fast** - Rust backend, optimized for performance
- 🎯 **Works Offline** - No internet required

---

## 🏗️ Architecture

### High-Level System Design

```
┌─────────────────────────────────────────────────────┐
│                   React Frontend                     │
│  ┌──────────────┐ ┌──────────────┐ ┌─────────────┐ │
│  │  SearchBar   │ │ MasonryGrid  │ │    Stats    │ │
│  │  (Cmd+K UI)  │ │  (Results)   │ │ (Dashboard) │ │
│  └──────────────┘ └──────────────┘ └─────────────┘ │
└─────────────────────────────────────────────────────┘
                         ↕ Tauri IPC
┌─────────────────────────────────────────────────────┐
│                   Rust Backend                       │
│  ┌─────────────┐ ┌──────────────┐ ┌──────────────┐ │
│  │   db.rs     │ │   clip.rs    │ │  watcher.rs  │ │
│  │ (Database)  │ │ (AI Model)   │ │(File Watch)  │ │
│  └─────────────┘ └──────────────┘ └──────────────┘ │
└─────────────────────────────────────────────────────┘
                         ↕
              ┌──────────────────────┐
              │   SQLite Database    │
              │  (screenshots.db)    │
              │   - Metadata         │
              │   - Embeddings       │
              │   - OCR Text         │
              └──────────────────────┘
```

### Core Modules

**Rust Backend:**
1. **`db` module** (`src-tauri/src/db/`)
   - SQLite operations
   - Vector storage (embeddings as BLOBs)
   - Cosine similarity search
   - Schema management

2. **`clip` module** (`src-tauri/src/clip/`)
   - CLIP model loading (ONNX)
   - Image encoding (screenshots → 512-dim vectors)
   - Text encoding (queries → 512-dim vectors)
   - Similarity computation

3. **`watcher` module** (`src-tauri/src/watcher/`)
   - File system monitoring (notify crate)
   - Screenshot detection
   - Thumbnail generation
   - Auto-indexing pipeline

**React Frontend:**
- **SearchBar** - Command palette (Cmd+K), powered by cmdk
- **MasonryGrid** - Pinterest-style screenshot grid
- **Stats** - Dashboard with metrics

### Data Flow

```
Screenshot taken (macOS)
    ↓
Saved to ~/Desktop (default)
    ↓
Watcher detects new .png file (2s debounce)
    ↓
Load image → Generate thumbnail
    ↓
CLIP model encodes image → 512-dim vector
    ↓
OCR extracts text (future)
    ↓
Store in SQLite: {path, embedding, ocr_text, thumbnail, timestamp}
    ↓
Ready for semantic search!

User types query: "screenshot with code"
    ↓
CLIP encodes query → 512-dim vector
    ↓
Compute cosine similarity with all stored embeddings
    ↓
Return top-K matches sorted by similarity
    ↓
Display in MasonryGrid
```

---

## 📁 Key Files

### Rust Backend (src-tauri/)

- **`src/main.rs`**
  - Tauri entry point
  - App state management (`AppState` with `Arc<Mutex<>>`)
  - Tauri command handlers (exposed to frontend)
  - Database initialization

- **`src/db/mod.rs`**
  - SQLite schema definition
  - CRUD operations for screenshots
  - Vector search (cosine similarity)
  - Embedding storage/retrieval

- **`src/clip/mod.rs`**
  - CLIP model integration (ONNX Runtime)
  - Image preprocessing
  - Text tokenization
  - Embedding generation
  - **Status:** Currently placeholder (returns dummy vectors)

- **`src/watcher/mod.rs`**
  - File system watcher setup (notify crate)
  - Screenshot detection logic
  - Debouncing (2-second delay)
  - Thumbnail generation (image crate)
  - Auto-indexing trigger

- **`Cargo.toml`**
  - Rust dependencies
  - Crate name: `eidetic`
  - Library name: `eidetic_lib`

- **`tauri.conf.json`**
  - App metadata (product name: "Eidetic", identifier: "com.eidetic.app")
  - Window configuration (1200x800)
  - Build settings

### Frontend (src/)

- **`App.tsx`**
  - Main React component
  - State management (search results, loading states)
  - Tauri command invocations
  - Layout structure

- **`components/SearchBar.tsx`**
  - Command palette UI (cmdk)
  - Search input handling
  - Keyboard shortcuts (Cmd+K)

- **`components/MasonryGrid.tsx`**
  - Pinterest-style grid layout (react-masonry-css)
  - Screenshot cards
  - Hover effects
  - Click to open functionality

- **`types/index.ts`**
  - TypeScript interfaces (Screenshot, SearchResult, AppConfig)
  - Type definitions for Tauri commands

- **`index.css`**
  - Tailwind v4 imports
  - Custom theme (@theme block)
  - Base styles

### Configuration

- **`package.json`** - NPM dependencies, scripts
- **`tailwind.config.js`** - Tailwind CSS v4 configuration
- **`postcss.config.js`** - PostCSS with @tailwindcss/postcss
- **`tsconfig.json`** - TypeScript compiler settings
- **`vite.config.ts`** - Vite build configuration

### Documentation

- **`README.md`** - Project overview, setup instructions
- **`docs/ARCHITECTURE.md`** - System design deep dive
- **`docs/GETTING_STARTED.md`** - Implementation guide
- **`docs/SETUP_COMPLETE.md`** - Setup checklist
- **`src-tauri/models/README.md`** - ONNX model setup guide
- **`CLAUDE.md`** - This file!

---

## 🛠️ Development Workflow

### Running the App

```bash
# Development mode (hot reload for frontend)
npm run tauri dev

# Build frontend only (for quick CSS/UI testing)
npm run dev

# Production build
npm run tauri build

# Frontend build only
npm run build
```

### Testing Approach

**Manual Testing:**
1. Place test screenshots in `~/Desktop`
2. Launch app: `npm run tauri dev`
3. Verify screenshots appear in grid
4. Test search: type "screenshot with X"
5. Check results relevance

**Debugging:**
- **Rust:** Use `println!("Debug: {}", value)` (appears in terminal)
- **TypeScript:** Use `console.log()` (appears in browser DevTools)
- **Tauri DevTools:** Ctrl+Shift+I (Chrome DevTools for frontend)

### Adding New Features

1. **Backend (Rust):**
   - Add function to appropriate module (`db.rs`, `clip.rs`, `watcher.rs`)
   - Use `Result<T, anyhow::Error>` for error handling
   - Expose via `#[tauri::command]` if frontend needs access
   - Convert errors to `String` for Tauri commands

2. **Frontend (React):**
   - Create component in `src/components/`
   - Define TypeScript interfaces in `src/types/index.ts`
   - Use Tailwind CSS for styling
   - Import and use in `App.tsx`

3. **Database Changes:**
   - Update schema in `src-tauri/src/db/mod.rs`
   - Add migration logic if needed
   - Update TypeScript interfaces to match

---

## 📊 Current State

### ✅ Completed

- [x] Project structure (Tauri v2 + React + TypeScript)
- [x] Directory structure (clip/, db/, watcher/, components/, types/, docs/)
- [x] All npm dependencies installed
- [x] Tailwind CSS v4 configured
- [x] Database module stubs created
- [x] File watcher module stubs created
- [x] CLIP module stubs created
- [x] TypeScript type definitions
- [x] Comprehensive documentation
- [x] Project renamed to "Eidetic"
- [x] Build verification (passes)

### 🚧 In Progress

- [ ] CLIP model integration (placeholder exists, returns dummy 512-dim vectors)
- [ ] Real ONNX model loading
- [ ] Image encoding implementation
- [ ] Text encoding implementation

### ⏳ Todo (Priority Order)

1. **Phase 1: Core Functionality**
   - [ ] Download/convert CLIP ONNX models (ViT-B/32 recommended)
   - [ ] Implement real CLIP inference in `clip.rs`
   - [ ] Add ONNX Runtime to Cargo.toml
   - [ ] Test embedding generation
   - [ ] Implement database operations in `db.rs`
   - [ ] Implement file watcher in `watcher.rs`

2. **Phase 2: UI Components**
   - [ ] Build SearchBar component
   - [ ] Build MasonryGrid component
   - [ ] Build Stats dashboard
   - [ ] Add loading states
   - [ ] Add error handling UI

3. **Phase 3: Advanced Features**
   - [ ] OCR implementation (Tesseract or macOS Vision Framework)
   - [ ] Migrate to sqlite-vec for production vector search
   - [ ] Add settings panel (folder selection, model options)
   - [ ] App icon design and integration
   - [ ] Global keyboard shortcut (Cmd+Shift+S)

4. **Phase 4: Polish & Distribution**
   - [ ] Binary size optimization
   - [ ] Performance profiling
   - [ ] Cross-platform testing (Windows, Linux)
   - [ ] Code signing (macOS)
   - [ ] Release packaging

---

## ⚠️ Known Issues/Limitations

### Current Limitations

1. **CLIP Model:**
   - ❌ Currently returns dummy vectors (512-dim of zeros)
   - ❌ No real image encoding
   - ❌ No real text encoding
   - ⚠️ Needs ONNX models in `src-tauri/models/`

2. **OCR:**
   - ❌ Not implemented (returns placeholder string)
   - ⚠️ Text search won't work until OCR added

3. **Vector Search:**
   - ⚠️ Uses basic cosine similarity (not optimized)
   - ⚠️ Not using sqlite-vec extension
   - ⚠️ May be slow with >1000 screenshots

4. **File Watching:**
   - ⚠️ Only watches `~/Desktop` (hardcoded)
   - ⚠️ macOS-specific path
   - ❌ No settings to change folder

5. **UI:**
   - ❌ No settings panel
   - ❌ No error messages displayed to user
   - ❌ No loading indicators
   - ❌ No keyboard shortcuts documented in UI

### Technical Debt

- TODO comments in code (search for "TODO:")
- Missing error handling in some paths
- No unit tests yet
- No integration tests yet
- No CI/CD pipeline

---

## 🎨 Code Patterns

### Rust Patterns

**Error Handling:**
```rust
// All functions return Result<T, anyhow::Error>
pub fn process_screenshot(path: &str) -> Result<Screenshot> {
    let image = image::open(path)?;
    let embedding = clip::encode_image(&image)?;
    Ok(Screenshot { path: path.to_string(), embedding })
}

// Tauri commands convert errors to String
#[tauri::command]
async fn search_screenshots(query: String) -> Result<Vec<SearchResult>, String> {
    search_impl(&query).map_err(|e| e.to_string())
}
```

**AppState Pattern:**
```rust
// Thread-safe shared state
pub struct AppState {
    pub db: Arc<Mutex<Database>>,
    pub clip: Arc<Mutex<ClipModel>>,
}

// Access in commands
#[tauri::command]
async fn my_command(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    // use db...
    Ok(())
}
```

**Async/Await:**
```rust
// Prefer async for I/O operations
async fn index_screenshot(path: &str) -> Result<()> {
    let bytes = tokio::fs::read(path).await?;
    // process...
    Ok(())
}
```

### TypeScript Patterns

**Interface Definitions:**
```typescript
// Use interfaces, not types
interface Screenshot {
  id: string;
  path: string;
  timestamp: number;
  embedding?: number[];
  thumbnail?: string;
}

// No 'any' - always type everything
const screenshots: Screenshot[] = [];
```

**Tauri Command Invocation:**
```typescript
import { invoke } from '@tauri-apps/api/core';

// Always type the return value
const results = await invoke<SearchResult[]>('search_screenshots', {
  query: 'code screenshot'
});
```

**React Component Pattern:**
```typescript
// Functional components with TypeScript
interface Props {
  screenshots: Screenshot[];
  onSelect: (id: string) => void;
}

export const MasonryGrid: React.FC<Props> = ({ screenshots, onSelect }) => {
  return (
    <div className="masonry-grid">
      {screenshots.map(s => (
        <div key={s.id} onClick={() => onSelect(s.id)}>
          {/* ... */}
        </div>
      ))}
    </div>
  );
};
```

### CSS Patterns

**Tailwind-Only Styling:**
```tsx
// Use Tailwind utilities, avoid custom CSS
<div className="flex items-center justify-between p-4 bg-white rounded-lg shadow-soft">
  <h2 className="text-lg font-semibold text-gray-900">Title</h2>
  <button className="px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700">
    Click Me
  </button>
</div>

// Custom theme in index.css @theme block
@theme {
  --color-primary-600: oklch(0.5 0.2 221.4);
}
```

---

## 🚀 Future Development

### Phase 1: Real AI Models (Next Priority)

**Goal:** Replace dummy CLIP implementation with real ONNX inference

**Tasks:**
1. Download CLIP ONNX models:
   - Text encoder: `clip-text.onnx`
   - Image encoder: `clip-image.onnx`
   - Recommend: ViT-B/32 (balance of quality/speed)
   - Quantized INT8 for smaller size

2. Add dependencies to `Cargo.toml`:
   ```toml
   ort = "2"  # ONNX Runtime
   tokenizers = "0.15"  # Text tokenization
   ndarray = "0.15"  # Array operations
   ```

3. Implement in `src-tauri/src/clip/mod.rs`:
   - Model loading
   - Image preprocessing (resize, normalize)
   - Text tokenization
   - Inference execution
   - Embedding extraction

**Resources:**
- [ONNX Model Zoo](https://github.com/onnx/models)
- [ort crate docs](https://docs.rs/ort/)
- [CLIP paper](https://arxiv.org/abs/2103.00020)

### Phase 2: OCR Integration

**Goal:** Extract text from screenshots for hybrid search (semantic + keyword)

**Options:**
1. **Tesseract OCR** (cross-platform)
   - Crate: `tesseract-rs`
   - Pros: Works on all platforms
   - Cons: Requires Tesseract installed

2. **macOS Vision Framework** (macOS only)
   - Use `objc` crate to call native APIs
   - Pros: Fast, accurate, no extra deps
   - Cons: macOS-only

**Implementation:**
- Add OCR text column to database
- Call OCR in watcher pipeline
- Combine with vector search (semantic OR keyword match)

### Phase 3: Production Vector Search

**Goal:** Replace basic cosine similarity with optimized sqlite-vec

**Why:**
- Current: O(n) scan of all embeddings (slow at scale)
- sqlite-vec: HNSW index, sub-millisecond search
- Supports 100k+ vectors efficiently

**Implementation:**
```sql
-- Create vector column
CREATE VIRTUAL TABLE vec_screenshots USING vec0(
  screenshot_id INTEGER PRIMARY KEY,
  embedding FLOAT[512]
);

-- Search with KNN
SELECT * FROM vec_screenshots
WHERE embedding MATCH ?
ORDER BY distance
LIMIT 10;
```

**Resources:**
- [sqlite-vec](https://github.com/asg017/sqlite-vss)

### Phase 4: Settings Panel

**Features:**
- Choose screenshot folder (default: ~/Desktop)
- Select CLIP model (small/medium/large)
- Set thumbnail size
- Configure debounce delay
- Dark mode toggle

### Phase 5: Cross-Platform

**Current:** macOS-focused (Desktop folder hardcoded)

**Todo:**
- Detect OS, use platform-specific screenshot paths
- Windows: `%USERPROFILE%\Pictures\Screenshots`
- Linux: `~/Pictures/Screenshots`
- Test on all platforms

---

## 🔧 Dependencies Rationale

### Rust Dependencies

**Tauri v2:**
- Why: Native performance, 10MB binaries, web tech UI, security
- Alternative considered: Electron (rejected: 100MB+ binaries, slower)

**SQLite (rusqlite):**
- Why: Embedded, no server, reliable, SQL power
- Alternative considered: JSON files (rejected: no queries), sled (rejected: immature)

**notify:**
- Why: Cross-platform file watching, mature, actively maintained
- Alternative considered: Manual polling (rejected: inefficient)

**image:**
- Why: Pure Rust, supports many formats, thumbnail generation
- Alternative considered: System APIs (rejected: platform-specific)

**anyhow:**
- Why: Ergonomic error handling, context chaining, small
- Alternative considered: thiserror (rejected: more boilerplate)

### Frontend Dependencies

**React 19:**
- Why: Mature ecosystem, fast, hooks simplify state
- Alternative considered: Svelte (rejected: smaller ecosystem), Vue (rejected: less TypeScript support)

**Tailwind CSS v4:**
- Why: Utility-first, fast dev, small bundle, v4 is faster
- Alternative considered: Custom CSS (rejected: hard to maintain), CSS-in-JS (rejected: runtime cost)

**cmdk:**
- Why: Beautiful command palette, keyboard-first, accessible
- Alternative considered: Custom modal (rejected: reinventing wheel)

**lucide-react:**
- Why: Beautiful icons, tree-shakeable, React-optimized
- Alternative considered: react-icons (rejected: bundle size)

**react-masonry-css:**
- Why: Pinterest-style grids, pure CSS (no JS layout thrashing)
- Alternative considered: react-masonry-component (rejected: JS-based, slower)

---

## 🎯 Design Decisions

### Local-First Architecture

**Decision:** All data processing happens on-device, no cloud/API calls

**Rationale:**
- **Privacy:** Screenshots often contain sensitive info (passwords, personal data)
- **Cost:** No cloud API costs (OpenAI CLIP API is $0.01/1000 images)
- **Reliability:** Works offline, no network dependency
- **Speed:** No network latency

**Trade-offs:**
- ❌ User must download models (~500MB)
- ❌ Can't sync across devices (future: optional)
- ✅ 100% private, 100% offline, $0 operating cost

### Vector Embeddings in BLOB

**Decision:** Store embeddings as raw bytes in SQLite BLOB column

**Rationale:**
- Portable: No custom SQLite extensions needed initially
- Simple: Standard SQL operations
- Flexible: Easy to migrate to sqlite-vec later

**Trade-offs:**
- ❌ Slower search (O(n) scan)
- ❌ No indexing
- ✅ Works everywhere, simple schema

**Migration Path:** Phase 3 will add sqlite-vec for production workloads

### Desktop Folder Watching

**Decision:** Default to `~/Desktop` for screenshot watching

**Rationale:**
- macOS default: Screenshots go to Desktop
- User expectation: Most users keep screenshots there
- Simple: No settings needed initially

**Trade-offs:**
- ❌ Hardcoded (not flexible)
- ❌ macOS-specific assumption
- ✅ Works for 80% use case

**Future:** Phase 4 adds settings to customize

### 2-Second Debounce

**Decision:** Wait 2 seconds after file created before processing

**Rationale:**
- macOS writes screenshots in chunks (not atomic)
- Prevents "file not found" errors
- Ensures thumbnail generation works

**Trade-offs:**
- ❌ 2-second delay before indexing
- ✅ Reliability, no race conditions

### 512-Dimensional Vectors

**Decision:** Use CLIP's native 512-dim embeddings (ViT-B/32)

**Rationale:**
- Standard CLIP output
- Good balance: quality vs. size
- 512 floats = 2KB per screenshot (manageable)

**Alternatives Considered:**
- 768-dim (ViT-L/14): Higher quality, but 50% larger
- 256-dim (compressed): Smaller, but quality loss

### Thumbnail Generation

**Decision:** Generate 200px width thumbnails, store as base64 in DB

**Rationale:**
- Faster grid rendering (no need to load full images)
- Smaller memory footprint
- Cached in database

**Trade-offs:**
- ❌ Larger database size
- ✅ Much faster UI

---

## ❓ When Claude Should Ask Questions

### Architecture Changes

**Always ask before:**
- Changing core modules (db, clip, watcher)
- Switching vector search approach
- Modifying database schema
- Changing model choice (e.g., different CLIP variant)

**Example:**
> "I notice you're using basic cosine similarity. Should I migrate to sqlite-vec now, or is that planned for later?"

### New Dependencies

**Always ask before adding:**
- New Rust crates (affects binary size)
- New npm packages (affects bundle size)
- External system dependencies (affects setup complexity)

**Example:**
> "I want to add `nalgebra` for faster vector math. This adds 500KB to binary. Should I proceed?"

### Security-Sensitive Features

**Always ask before implementing:**
- File system access beyond screenshots folder
- Network requests (contradicts local-first)
- Executing external commands
- Reading/writing outside app data directory

**Example:**
> "To support cloud sync, I need to add network code. This contradicts the local-first architecture. Confirm?"

### UX Decisions

**Always ask when:**
- Changing default behavior
- Modifying keyboard shortcuts
- Altering search ranking logic
- Changing UI layout significantly

**Example:**
> "Should search results show newest-first or best-match-first by default?"

### Performance Trade-offs

**Ask when:**
- Optimization might sacrifice readability
- Memory vs. speed trade-off exists
- Binary size increases >100KB

**Example:**
> "I can make search 2x faster by caching embeddings in memory, but this uses 50MB RAM. Worth it?"

---

## 📝 Coding Style Preferences

### Rust Style

**Error Handling:**
```rust
// ✅ Good: Use anyhow::Result, add context
use anyhow::{Context, Result};

pub fn load_image(path: &str) -> Result<DynamicImage> {
    image::open(path)
        .context(format!("Failed to open image: {}", path))?
}

// ❌ Bad: Unwrap or expect
let img = image::open(path).unwrap();  // Don't do this!
```

**Async/Await:**
```rust
// ✅ Good: Use async for I/O
async fn process_file(path: &str) -> Result<()> {
    let bytes = tokio::fs::read(path).await?;
    // process...
    Ok(())
}

// ❌ Bad: Blocking I/O in async context
async fn bad_process(path: &str) -> Result<()> {
    let bytes = std::fs::read(path)?;  // Blocks executor!
    Ok(())
}
```

**Debugging:**
```rust
// ✅ Good: Helpful debug prints
println!("Processing screenshot: {} (size: {} bytes)", path, bytes.len());

// ❌ Bad: No context
println!("Processing");
```

**Naming:**
```rust
// ✅ Good: Descriptive names
let screenshot_embedding = clip.encode_image(&img)?;

// ❌ Bad: Abbreviated
let se = clip.enc(&img)?;
```

### TypeScript Style

**Type Annotations:**
```typescript
// ✅ Good: Explicit types, no 'any'
interface SearchResult {
  screenshot: Screenshot;
  similarity: number;
}

const search = async (query: string): Promise<SearchResult[]> => {
  return await invoke<SearchResult[]>('search', { query });
};

// ❌ Bad: Using 'any'
const search = async (query: any): Promise<any> => { /* ... */ };
```

**Use Interfaces:**
```typescript
// ✅ Good: Interface for object shapes
interface Props {
  screenshots: Screenshot[];
  onSelect: (id: string) => void;
}

// ❌ Bad: Type alias for simple objects
type Props = {
  screenshots: Screenshot[];
  onSelect: (id: string) => void;
};
```

### React Style

**Functional Components:**
```typescript
// ✅ Good: Functional component with FC type
interface Props {
  title: string;
}

export const Header: React.FC<Props> = ({ title }) => {
  return <h1>{title}</h1>;
};

// ❌ Bad: Class component (we don't use these)
class Header extends React.Component<Props> {
  render() { return <h1>{this.props.title}</h1>; }
}
```

**Hooks:**
```typescript
// ✅ Good: useState with proper types
const [results, setResults] = useState<SearchResult[]>([]);

// ❌ Bad: No type annotation
const [results, setResults] = useState([]);
```

### CSS Style

**Tailwind Only:**
```tsx
// ✅ Good: Pure Tailwind utilities
<div className="flex items-center gap-4 p-6 bg-white rounded-lg shadow-soft">
  <h2 className="text-xl font-semibold text-gray-900">Title</h2>
</div>

// ❌ Bad: Inline styles
<div style={{ display: 'flex', padding: '24px' }}>
  <h2 style={{ fontSize: '20px' }}>Title</h2>
</div>

// ❌ Bad: Custom CSS classes (avoid unless absolutely necessary)
<div className="my-custom-card">  {/* Don't create custom classes */}
```

**Responsive Design:**
```tsx
// ✅ Good: Mobile-first responsive
<div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">

// ❌ Bad: Desktop-only
<div className="grid grid-cols-3 gap-4">
```

### Comments Style

**Rust Comments:**
```rust
// ✅ Good: Explain why, not what
// Wait 2 seconds to ensure file is fully written
tokio::time::sleep(Duration::from_secs(2)).await;

// ❌ Bad: Obvious comments
// Sleep for 2 seconds
tokio::time::sleep(Duration::from_secs(2)).await;
```

**TypeScript Comments:**
```typescript
// ✅ Good: JSDoc for public functions
/**
 * Searches screenshots using semantic similarity.
 * @param query - Natural language search query
 * @returns Array of matching screenshots sorted by relevance
 */
export const searchScreenshots = async (query: string): Promise<SearchResult[]> => {
  // ...
};
```

---

## 🎨 Branding Notes

### Official Name

**App Name:** Eidetic (pronounced: eye-DET-ik)

**Full Name:** Eidetic - Contextual Screenshot Search

**Tagline Options:**
1. "Photographic memory for your screenshots" (preferred)
2. "Search screenshots like you remember them"
3. "Find any screenshot by vibe, not keywords"
4. "Your screenshots, perfectly recalled"

### Visual Identity

**Theme:**
- Brain/memory imagery
- Clean, minimal aesthetic
- Focus on speed and clarity
- Modern, professional look

**Color Scheme:**
- Primary: Blue (oklch based, defined in Tailwind theme)
- Accent: Subtle grays
- Avoid: Heavy blacks, busy patterns

**Icon Concept:**
- Brain outline
- Camera + brain fusion
- Magnifying glass over photo grid
- Abstract memory/recall symbol

### Naming Conventions

**Always use:**
- "Eidetic" (not "VScreenshot" or "Contextual Screenshot Search")
- Product name: "Eidetic"
- Window title: "Eidetic"
- App identifier: `com.eidetic.app`

**In Documentation:**
- First mention: "Eidetic - Contextual Screenshot Search"
- Subsequent: "Eidetic"
- When explaining: "Eidetic (photographic memory for screenshots)"

**Avoid:**
- Old names (VScreenshot, etc.)
- Generic terms ("screenshot app", "search tool")
- Overly technical descriptions in user-facing text

### Voice & Tone

**User-Facing Text:**
- Friendly, approachable
- Clear, jargon-free
- Focus on benefits, not tech
- Example: "Find screenshots naturally" (not "Semantic vector search")

**Developer Documentation:**
- Technical, precise
- Include architecture details
- Explain trade-offs
- Example: "Uses CLIP embeddings for semantic similarity"

---

## 📚 Additional Resources

### Documentation

- [Tauri v2 Docs](https://tauri.app/)
- [CLIP Paper (arXiv)](https://arxiv.org/abs/2103.00020)
- [ONNX Runtime Docs](https://onnxruntime.ai/)
- [SQLite Docs](https://www.sqlite.org/docs.html)
- [Rust Book](https://doc.rust-lang.org/book/)
- [React Docs](https://react.dev/)
- [Tailwind CSS v4 Docs](https://tailwindcss.com/)

### Project Files

- **README.md** - User-facing project overview
- **docs/ARCHITECTURE.md** - Deep technical architecture
- **docs/GETTING_STARTED.md** - Setup and implementation guide
- **docs/SETUP_COMPLETE.md** - Checklist of completed setup
- **PROJECT_STRUCTURE.txt** - Visual file tree

### Quick Links

- [GitHub Issues](https://github.com/anthropics/claude-code/issues) (for Claude Code feedback)
- [Tauri Prerequisites](https://tauri.app/start/prerequisites/)
- [ONNX Model Zoo](https://github.com/onnx/models)

---

## 🔄 Keeping This File Updated

**When to update CLAUDE.md:**
- ✅ Major architecture changes
- ✅ New modules/features added
- ✅ Dependencies added/removed
- ✅ Known issues resolved
- ✅ Development phases completed
- ✅ Coding patterns changed

**Who updates:**
- AI assistant should propose updates when making significant changes
- Human developer should review and approve
- Keep this file as single source of truth for AI context

**Format:**
- Use clear Markdown headers
- Include code examples where helpful
- Use emoji indicators (✅ ⏳ 🚧 ❌ ⚠️) for visual scanning
- Keep sections concise but complete

---

**Last Updated:** 2025-12-11
**Version:** 1.0.0
**Status:** ✅ Initial project setup complete, ready for implementation
