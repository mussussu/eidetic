# Eidetic - Development Roadmap

## Current Status: v0.1.0 - Core Features Complete ✅

The application has a working foundation with placeholder AI. Below are the next steps to reach production quality.

---

## Phase 1: Real AI Integration 🚀 (PRIORITY)

### [ ] Integrate Real CLIP ONNX Models

**Why:** Currently using dummy embeddings (all 0.1) - search doesn't work properly

**Tasks:**
- [ ] Download or convert CLIP ViT-B/32 ONNX models
  - Image encoder: `clip-image.onnx` (~350MB)
  - Text encoder: `clip-text.onnx` (~150MB)
- [ ] Add ONNX Runtime dependency to `Cargo.toml`
  ```toml
  ort = "2.0"
  ndarray = "0.15"
  tokenizers = "0.15"
  ```
- [ ] Implement real `encode_image()` in `clip.rs`
  - Image preprocessing (resize 224x224, normalize)
  - ONNX inference
  - Extract 512-dim embedding
- [ ] Implement real `encode_text()` in `clip.rs`
  - BPE tokenization (77 tokens max)
  - ONNX inference
  - Extract embedding from [EOS] token
- [ ] Test semantic search quality
- [ ] Benchmark performance (target: <100ms per image)

**Resources:**
- [ONNX Model Zoo](https://github.com/onnx/models)
- [OpenAI CLIP](https://github.com/openai/CLIP)
- [ort crate docs](https://docs.rs/ort/)

**Estimated Time:** 1-2 days

---

## Phase 2: OCR Text Extraction 📝

### [ ] Add OCR Functionality

**Why:** Enable hybrid search (semantic + keyword matching)

**Option A: macOS Vision Framework** (Recommended for v1)
- [ ] Add `objc` crate dependency
- [ ] Implement native Vision API calls
- [ ] Extract text from screenshots
- [ ] Test accuracy on various screenshot types

**Pros:** Fast, accurate, no external dependencies
**Cons:** macOS-only

**Option B: Tesseract OCR** (For cross-platform)
- [ ] Add `tesseract-rs` dependency
- [ ] Install Tesseract system dependency
- [ ] Implement OCR pipeline
- [ ] Test on macOS/Windows/Linux

**Pros:** Cross-platform
**Cons:** Requires external installation

**Tasks:**
- [ ] Choose OCR approach (Vision or Tesseract)
- [ ] Update `extract_ocr_text()` in `watcher.rs`
- [ ] Store OCR text in database
- [ ] Add keyword search alongside semantic search
- [ ] Test OCR quality on code screenshots
- [ ] Handle non-English text

**Estimated Time:** 2-3 days

---

## Phase 3: Production Vector Search 🔍

### [ ] Migrate to sqlite-vec for Optimized Search

**Why:** Current O(n) search is slow with >1000 screenshots

**Tasks:**
- [ ] Add `sqlite-vec` extension
- [ ] Create vector virtual table
  ```sql
  CREATE VIRTUAL TABLE vec_screenshots USING vec0(
    screenshot_id INTEGER PRIMARY KEY,
    embedding FLOAT[512]
  );
  ```
- [ ] Update `search_by_vector()` to use KNN search
- [ ] Add HNSW index configuration
- [ ] Benchmark search speed (target: <10ms for 10k screenshots)
- [ ] Migrate existing embeddings to new table

**Expected Improvement:**
- Current: O(n) linear scan
- With sqlite-vec: O(log n) HNSW search
- 100x faster for large datasets

**Resources:**
- [sqlite-vec GitHub](https://github.com/asg017/sqlite-vss)

**Estimated Time:** 1 day

---

## Phase 4: Settings & Configuration ⚙️

### [ ] Add Settings Panel

**Features:**
- [ ] Choose screenshot folder (not just Desktop)
  - File picker dialog
  - Multiple folder support
  - Save to config file
- [ ] Select CLIP model size
  - Small (ViT-B/16)
  - Medium (ViT-B/32) - default
  - Large (ViT-L/14)
- [ ] Configure thumbnail size
  - 200px, 400px, 600px options
- [ ] Set debounce delay (1s, 2s, 5s)
- [ ] Dark mode toggle
- [ ] Auto-launch on startup
- [ ] Keyboard shortcut customization

**UI:**
- [ ] Settings icon in header
- [ ] Modal with tabs (General, Folders, Advanced)
- [ ] Save settings to JSON file
- [ ] Apply settings without restart

**Estimated Time:** 2-3 days

---

## Phase 5: Branding & Polish 🎨

### [ ] Create App Icon

**Requirements:**
- macOS icon sizes: 16x16 to 1024x1024
- Icon theme: Brain + magnifying glass or camera
- Color: Blue/purple gradient (matches app)

**Tasks:**
- [ ] Design icon in Figma/Sketch
- [ ] Export all required sizes
- [ ] Update `src-tauri/icons/` folder
- [ ] Test icon in Dock, Finder, Spotlight

**Tools:**
- [IconKitchen](https://icon.kitchen/)
- [Figma](https://www.figma.com/)

**Estimated Time:** 0.5 day

### [ ] Write Comprehensive README

**Sections:**
- [ ] Hero section with screenshot
- [ ] Key features (bullet points)
- [ ] Installation instructions
- [ ] Quick start guide
- [ ] How it works (architecture diagram)
- [ ] Privacy statement (100% local)
- [ ] FAQ
- [ ] Contributing guide
- [ ] License (MIT)

**Estimated Time:** 0.5 day

---

## Phase 6: Cross-Platform Support 🌍

### [ ] Windows Support

**Tasks:**
- [ ] Update screenshot folder detection
  - Default: `%USERPROFILE%\Pictures\Screenshots`
- [ ] Test file watcher on Windows
- [ ] Build Windows installer (.msi)
- [ ] Test on Windows 10/11

**Estimated Time:** 1 day

### [ ] Linux Support

**Tasks:**
- [ ] Update screenshot folder detection
  - Default: `~/Pictures` or `~/Screenshots`
- [ ] Test file watcher on Linux
- [ ] Build AppImage/deb/rpm
- [ ] Test on Ubuntu 22.04

**Estimated Time:** 1 day

---

## Phase 7: Advanced Features 🚀

### [ ] Cloud Sync (Optional)

**Why:** Sync screenshots across devices

**Approach:**
- [ ] End-to-end encryption
- [ ] User-owned storage (iCloud, Dropbox, S3)
- [ ] Conflict resolution
- [ ] Bandwidth optimization (only sync metadata + embeddings, not full images)

**Estimated Time:** 1 week

### [ ] Browser Extension

**Why:** Capture and search web screenshots

**Tasks:**
- [ ] Chrome extension for screenshot capture
- [ ] Communicate with local app via native messaging
- [ ] Auto-index web screenshots

**Estimated Time:** 3-5 days

### [ ] Smart Collections

**Why:** Auto-organize screenshots

**Features:**
- [ ] Detect screenshot type (code, design, chat, etc.)
- [ ] Auto-tag based on content
- [ ] Create smart folders (e.g., "All Code Screenshots")

**Estimated Time:** 2-3 days

---

## Performance Optimizations 📊

### [ ] Optimize Binary Size

**Current:** ~15MB total

**Targets:**
- [ ] Enable LTO (Link-Time Optimization)
- [ ] Use `opt-level = "z"` for release
- [ ] Strip debug symbols
- [ ] Quantize CLIP models (INT8)

**Target:** <10MB total

### [ ] Improve Indexing Speed

**Current:** ~2s per screenshot (with 2s debounce)

**Optimizations:**
- [ ] Batch process on startup
- [ ] Parallel thumbnail generation
- [ ] GPU acceleration for CLIP (optional)

**Target:** <500ms per screenshot

### [ ] Reduce Memory Usage

**Current:** ~100MB (with CLIP loaded)

**Optimizations:**
- [ ] Lazy-load CLIP model
- [ ] Unload model when idle
- [ ] Stream large images

**Target:** <50MB idle, <150MB active

---

## Testing & Quality 🧪

### [ ] Add Unit Tests

**Rust:**
- [ ] Database operations (CRUD, search)
- [ ] CLIP encoding (with mock models)
- [ ] File watcher logic

**TypeScript:**
- [ ] Utility functions (formatters, sorting)
- [ ] Component rendering (React Testing Library)

**Target:** 80% code coverage

### [ ] Add Integration Tests

**End-to-End:**
- [ ] Full search workflow
- [ ] Screenshot indexing pipeline
- [ ] Delete functionality

**Tools:** Tauri WebDriver

### [ ] Performance Testing

**Benchmarks:**
- [ ] Search speed (1k, 10k, 100k screenshots)
- [ ] Indexing throughput (screenshots/second)
- [ ] Memory usage over time

---

## Documentation 📚

### [ ] API Documentation

**Rust:**
- [ ] Generate rustdoc: `cargo doc --open`
- [ ] Add module-level docs
- [ ] Add function examples

**TypeScript:**
- [ ] Generate TSDoc
- [ ] Document component props

### [ ] User Guide

**Topics:**
- [ ] Getting started
- [ ] Search tips (how to write good queries)
- [ ] Keyboard shortcuts reference
- [ ] Troubleshooting common issues

### [ ] Video Tutorial

- [ ] Record demo video (2-3 minutes)
- [ ] Upload to YouTube
- [ ] Embed in README

---

## Release Preparation 🎁

### [ ] v0.2.0 - CLIP Integration

**Checklist:**
- [ ] Real CLIP models integrated
- [ ] Search quality validated
- [ ] Performance benchmarked
- [ ] README updated
- [ ] Release notes written

### [ ] v0.3.0 - OCR + Settings

**Checklist:**
- [ ] OCR working
- [ ] Settings panel complete
- [ ] Multiple folder support
- [ ] User testing completed

### [ ] v1.0.0 - Production Release

**Checklist:**
- [ ] All core features complete
- [ ] Cross-platform support (macOS, Windows, Linux)
- [ ] Comprehensive testing
- [ ] App icon designed
- [ ] Website/landing page created
- [ ] Code signing (macOS)
- [ ] Notarization (macOS)
- [ ] Release on GitHub
- [ ] Submit to Homebrew (macOS)

---

## Future Ideas 💡

**Low Priority / Nice-to-Have:**

- [ ] Video screenshot support (frame extraction)
- [ ] PDF text extraction
- [ ] Screenshot annotations (draw on images before saving)
- [ ] Share screenshots via link (with expiry)
- [ ] Mobile app (iOS/Android) for viewing
- [ ] CLI tool for power users
- [ ] Alfred/Raycast workflow integration
- [ ] Obsidian/Notion plugin for embedding screenshots

---

## Community & Growth 🌱

### [ ] Open Source Preparation

- [ ] Add CONTRIBUTING.md
- [ ] Create issue templates
- [ ] Set up GitHub Actions CI/CD
- [ ] Add code of conduct
- [ ] Create Discord/Slack community

### [ ] Marketing

- [ ] Tweet launch announcement
- [ ] Post on Hacker News
- [ ] Post on Reddit (r/macapps, r/productivity)
- [ ] Product Hunt launch
- [ ] Write blog post about architecture

---

**Priority Order:**
1. **Phase 1** (CLIP) - Critical for functionality
2. **Phase 2** (OCR) - Major feature
3. **Phase 3** (sqlite-vec) - Performance
4. **Phase 4** (Settings) - User experience
5. **Phase 5** (Branding) - Polish for release
6. **Phases 6-7** - Post-launch

**Next Immediate Step:** Start Phase 1 - Download CLIP models and integrate ONNX Runtime.
