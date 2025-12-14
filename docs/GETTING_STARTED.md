# Getting Started

## Project Setup Complete! ✨

Your Eidetic project has been initialized with the following structure:

```
eidetic/
├── src/                          # React frontend
│   ├── components/              # React components (ready for your UI)
│   ├── types/                   # TypeScript definitions
│   │   └── index.ts            # Core type definitions
│   ├── App.tsx                 # Main app component
│   ├── main.tsx                # React entry point
│   └── index.css               # Tailwind CSS styles
│
├── src-tauri/                   # Rust backend
│   ├── src/
│   │   ├── clip/               # CLIP model module
│   │   ├── db/                 # Database module
│   │   ├── watcher/            # File watcher module
│   │   ├── main.rs            # Tauri app entry
│   │   └── lib.rs             # Rust library
│   ├── models/                 # ONNX models directory
│   └── Cargo.toml             # Rust dependencies
│
└── docs/                        # Documentation
    ├── ARCHITECTURE.md         # System architecture
    └── GETTING_STARTED.md      # This file
```

## Installed Dependencies

### Frontend
- ✅ React 19 + TypeScript
- ✅ Tailwind CSS 4 (configured)
- ✅ Vite (build tool)
- ✅ @tauri-apps/api
- ✅ @tauri-apps/plugin-global-shortcut
- ✅ cmdk (command palette)
- ✅ react-masonry-css (grid layout)
- ✅ lucide-react (icons)

### Backend
- ✅ Tauri v2 framework
- ✅ Serde (JSON serialization)

## Next Steps

### 1. Download CLIP Models

Before the app can work, you need CLIP ONNX models:

1. Visit the [ONNX Model Zoo](https://github.com/onnx/models) or convert models yourself
2. Place the following files in `src-tauri/models/`:
   - `clip-text.onnx` - Text encoder
   - `clip-image.onnx` - Image encoder

See [src-tauri/models/README.md](../src-tauri/models/README.md) for details.

### 2. Add Rust Dependencies

Add these to `src-tauri/Cargo.toml`:

```toml
[dependencies]
# Existing dependencies...
ort = "2"                    # ONNX Runtime
rusqlite = { version = "0.32", features = ["bundled"] }
notify = "6"                  # File system watcher
image = "0.25"               # Image processing
```

### 3. Implement Core Modules

#### CLIP Module (`src-tauri/src/clip/mod.rs`)
- Load ONNX models
- Encode images and text
- Compute similarity scores

#### Database Module (`src-tauri/src/db/mod.rs`)
- SQLite connection
- Store/retrieve embeddings
- Search functionality

#### Watcher Module (`src-tauri/src/watcher/mod.rs`)
- Monitor screenshot directories
- Auto-index new files

### 4. Build the UI

Create components in `src/components/`:
- `SearchBar.tsx` - Main search input
- `ResultsGrid.tsx` - Screenshot grid with masonry layout
- `CommandPalette.tsx` - Quick access overlay
- `SettingsPanel.tsx` - Configuration UI

### 5. Run the App

```bash
# Development mode
npm run tauri dev

# Build for production
npm run tauri build
```

## Development Tips

### Hot Reload
- Frontend changes reload automatically
- Rust changes require restart

### Debugging
- Frontend: Chrome DevTools (Ctrl+Shift+I)
- Backend: `println!()` or `dbg!()` macros

### Testing Search
Once implemented:
1. Add some screenshots to your Pictures folder
2. Launch the app
3. Type natural language queries like:
   - "screenshot with code"
   - "image with a blue button"
   - "diagram showing architecture"

## Resources

- [Tauri Documentation](https://tauri.app/start/)
- [CLIP Paper](https://arxiv.org/abs/2103.00020)
- [ONNX Runtime Rust](https://docs.rs/ort/)
- [SQLite Vector Extensions](https://github.com/asg017/sqlite-vss)

## Need Help?

Check out:
- [ARCHITECTURE.md](./ARCHITECTURE.md) - System design overview
- [README.md](../README.md) - Project overview
- [Tauri Discord](https://discord.com/invite/tauri)

Happy coding! 🚀
