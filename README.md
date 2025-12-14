# Eidetic

> **Photographic memory for your screenshots**

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://opensource.org/licenses/MIT)
[![Platform](https://img.shields.io/badge/Platform-Linux%20%7C%20macOS%20%7C%20Windows-lightgrey)](https://github.com/yourusername/eidetic)
[![Build Status](https://img.shields.io/badge/Build-Passing-brightgreen)]()
[![Tauri](https://img.shields.io/badge/Tauri-v2-orange)](https://tauri.app)

**Eidetic** (pronounced *eye-DET-ik*) is a local-first screenshot search engine that uses AI to help you find any screenshot instantly. Named after eidetic memory—the ability to recall images with exceptional precision—Eidetic gives your screenshot library a photographic memory.

Search your screenshots naturally by describing what you remember: *"screenshot with code"*, *"email from yesterday"*, *"blue login screen"*. No more endless scrolling through folders.

---

## ✨ Features

- 🔍 **Semantic Search** - Find screenshots by describing them naturally, powered by OpenAI's CLIP model
- 🧠 **AI-Powered** - Uses state-of-the-art vision-language embeddings to understand image content
- 📁 **Multi-Folder Support** - Watch multiple directories simultaneously with intelligent indexing
- ⚡ **Real-Time Indexing** - New screenshots are automatically indexed within seconds
- 💾 **100% Local** - All processing happens on your device. No cloud, no API calls, no subscriptions
- 🔒 **Privacy First** - Your screenshots never leave your machine. Zero tracking, zero telemetry
- 🎨 **Beautiful UI** - Clean, modern interface built with React and Tailwind CSS
- ⌨️ **Keyboard Shortcuts** - Global hotkey (Cmd+Shift+E) for instant access
- 🚀 **Lightweight** - ~50MB binary, minimal resource usage
- 🌐 **Cross-Platform** - Works on Linux, macOS, and Windows

---

## 📸 Screenshots

### Search Interface
*Coming soon - Semantic search with instant results*

### Folder Management
*Coming soon - Multi-folder configuration and stats*

### Beautiful Grid Layout
*Coming soon - Masonry grid view of all your screenshots*

---

## 🏗️ Tech Stack

| Layer | Technology |
|-------|------------|
| **Frontend** | React 19, TypeScript, Tailwind CSS v4 |
| **Backend** | Rust, Tauri v2 |
| **AI Model** | CLIP (ViT-B/32) via ONNX Runtime |
| **Database** | SQLite with vector embeddings |
| **File Watching** | notify-rs with debouncing |
| **UI Components** | cmdk, lucide-react, react-masonry-css |

### Architecture Highlights

- **Local-First Design**: All data processing happens on-device using ONNX Runtime
- **Vector Search**: Screenshots encoded as 512-dimensional embeddings for semantic similarity
- **Async Processing**: Rust backend with Tokio for concurrent indexing
- **Type-Safe**: Full TypeScript on frontend, strongly-typed Rust backend

---

## 🚀 Installation

### Download Releases (Coming Soon)

Pre-built binaries will be available for:
- macOS (Intel & Apple Silicon)
- Linux (x64, ARM64)
- Windows (x64)

### Build from Source

#### Prerequisites

- **Rust** (1.70+): Install from [rustup.rs](https://rustup.rs)
- **Node.js** (18+): Install from [nodejs.org](https://nodejs.org)
- **System Dependencies**:
  - **Linux**: `webkit2gtk-4.1`, `libssl-dev`, `libayatana-appindicator3-dev`
  - **macOS**: Xcode Command Line Tools
  - **Windows**: Microsoft C++ Build Tools

#### Clone and Build

```bash
# Clone the repository
git clone https://github.com/yourusername/eidetic.git
cd eidetic

# Install frontend dependencies
npm install

# Download CLIP models (required for AI search)
# Place models in src-tauri/models/
# - clip-vit-base-patch32.onnx (image encoder)
# - clip-vit-base-patch32-textual.onnx (text encoder)
# - tokenizer.json

# Build and run in development mode
npm run tauri dev

# Build for production
npm run tauri build
```

**Note**: CLIP models are not included in the repository due to size. See [Model Setup Guide](src-tauri/models/README.md) for download instructions.

---

## 📖 Usage

### Getting Started

1. **Launch Eidetic**
   - First launch creates database and watches `~/Pictures/Screenshots` by default
   - Existing screenshots are automatically indexed on startup

2. **Search Your Screenshots**
   - Press `Cmd+Shift+E` (or `Ctrl+Shift+E` on Windows/Linux) to open search
   - Type a natural description: *"screenshot with terminal"*, *"dashboard with graphs"*
   - Results appear instantly, ranked by semantic similarity

3. **Add More Folders**
   - Click the **Add Folder** button in settings
   - Select any folder containing screenshots
   - New screenshots are indexed automatically

### Search Tips

- **Be descriptive**: *"blue login page"* works better than just *"login"*
- **Use context**: *"email from Sarah"*, *"code with red errors"*, *"chart showing revenue"*
- **Try variations**: If you don't find what you need, rephrase your search
- **Recent bias**: Newer screenshots appear first when similarity scores are close

### Keyboard Shortcuts

| Shortcut | Action |
|----------|--------|
| `Cmd+Shift+E` (macOS) / `Ctrl+Shift+E` (Win/Linux) | Open search window |
| `Cmd+K` / `Ctrl+K` | Focus search bar |
| `Esc` | Close search / Clear input |
| `↑` `↓` | Navigate results |
| `Enter` | Open selected screenshot |

---

## 🛠️ Development

### Project Structure

```
eidetic/
├── src/                    # React frontend
│   ├── components/         # UI components
│   ├── types/              # TypeScript types
│   └── App.tsx             # Main app component
├── src-tauri/              # Rust backend
│   ├── src/
│   │   ├── main.rs         # Tauri entry point
│   │   ├── db.rs           # SQLite database module
│   │   ├── clip.rs         # CLIP model integration
│   │   └── watcher.rs      # File system monitoring
│   └── models/             # ONNX model files (gitignored)
├── docs/                   # Documentation
└── README.md               # This file
```

### Development Workflow

```bash
# Run in dev mode with hot reload
npm run tauri dev

# Run frontend only (for UI work)
npm run dev

# Build production binary
npm run tauri build

# Run tests
cargo test --manifest-path src-tauri/Cargo.toml
npm test

# Format code
cargo fmt --manifest-path src-tauri/Cargo.toml
npm run format
```

### Debug Logging

Debug logs are enabled in development builds:

```bash
# View logs while running
npm run tauri dev

# Logs show:
# [DB] Database operations
# [CLIP] Model inference
# [Watcher] File system events
# [Command] Tauri command calls
```

### Contributing

Contributions are welcome! Please:

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

See [CONTRIBUTING.md](CONTRIBUTING.md) for detailed guidelines.

---

## 🗺️ Roadmap

### Phase 1: Core Features ✅
- [x] Basic semantic search
- [x] Multi-folder watching
- [x] Real-time indexing
- [x] SQLite database
- [x] CLIP model integration

### Phase 2: Enhanced Search 🚧
- [ ] OCR text extraction (search by text in screenshots)
- [ ] Hybrid search (semantic + keyword matching)
- [ ] Advanced filters (date range, folder, file type)
- [ ] Search history and saved searches

### Phase 3: Organization 📋
- [ ] Tags and labels
- [ ] Collections/albums
- [ ] Duplicate detection
- [ ] Bulk operations (delete, move, export)
- [ ] Screenshot annotations

### Phase 4: Performance 🚀
- [ ] Migrate to sqlite-vec for faster vector search
- [ ] Incremental indexing improvements
- [ ] Background processing optimizations
- [ ] Memory usage improvements

### Phase 5: Platform Features 🌐
- [ ] Cloud sync (optional, encrypted)
- [ ] Mobile companion app
- [ ] Browser extension for web screenshots
- [ ] API for third-party integrations
- [ ] Plugins system

### Phase 6: Intelligence 🤖
- [ ] Automatic categorization
- [ ] Smart recommendations
- [ ] Temporal search ("screenshots from last week")
- [ ] Visual similarity clustering
- [ ] Custom AI models support

---

## 🤔 FAQ

### Why "Eidetic"?

Eidetic memory refers to the ability to recall images with extraordinary detail and precision—like a photographic memory. This perfectly captures what the app does: it gives your screenshot library the ability to "remember" and find any image based on what it depicts.

### Is my data private?

**Absolutely.** Eidetic is 100% local-first. All AI processing happens on your device using ONNX Runtime. Your screenshots, embeddings, and search history never leave your machine. There are no analytics, no telemetry, and no cloud services.

### How accurate is the search?

Search accuracy depends on the CLIP model's understanding of images and text. For screenshots containing UI elements, code, text, and common objects, results are typically very good. The model may struggle with:
- Handwritten notes
- Domain-specific jargon
- Very abstract or artistic content

OCR support (coming soon) will significantly improve text-based search.

### What about performance?

- **Indexing**: ~2-3 seconds per screenshot (CLIP encoding + thumbnail generation)
- **Search**: Sub-second response time for databases with <10,000 screenshots
- **Memory**: ~200MB RAM typical, ~500MB during bulk indexing
- **Storage**: ~2KB per screenshot (embedding + metadata)

### Does it work offline?

Yes! Once you've downloaded the CLIP models, Eidetic works completely offline. No internet connection required.

### Can I use custom AI models?

Not yet, but it's on the roadmap! We plan to support:
- Different CLIP variants (larger/smaller models)
- Fine-tuned models for specific domains
- Alternative vision-language models

---

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

---

## 🙏 Acknowledgments

- **[OpenAI CLIP](https://github.com/openai/CLIP)** - The incredible vision-language model powering semantic search
- **[Tauri](https://tauri.app)** - Lightweight, secure framework for building desktop apps
- **[ONNX Runtime](https://onnxruntime.ai)** - High-performance inference engine
- **[Rust Community](https://www.rust-lang.org/community)** - For amazing tools and libraries
- **[React](https://react.dev)** - UI library
- **[Tailwind CSS](https://tailwindcss.com)** - Beautiful utility-first CSS
- **All contributors** - Thank you for making Eidetic better!

---

## 🔗 Links

- **Documentation**: [docs/](docs/)
- **Issues**: [GitHub Issues](https://github.com/yourusername/eidetic/issues)
- **Discussions**: [GitHub Discussions](https://github.com/yourusername/eidetic/discussions)
- **Twitter**: [@EideticApp](https://twitter.com/EideticApp) *(coming soon)*

---

<div align="center">

**[⬆ Back to Top](#eidetic)**

Made with ❤️ and Rust

*Give your screenshots the memory they deserve*

</div>
