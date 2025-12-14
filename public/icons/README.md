# App Icons

This directory contains placeholder for app icons.

## Required Sizes

For production, generate icons in these sizes:

- **16x16** - Menu bar icon
- **32x32** - Retina menu bar
- **128x128** - App listing
- **256x256** - Standard display
- **512x512** - Retina display
- **1024x1024** - macOS App Store

## Design Guidelines

- **Theme:** Brain + magnifying glass or camera
- **Colors:** Blue/purple gradient (matches app branding)
- **Style:** Modern, minimal, recognizable at small sizes
- **Background:** Transparent or with subtle gradient

## Tools

Use these tools to generate icons:

1. **IconKitchen** - https://icon.kitchen/
2. **Figma** - https://www.figma.com/
3. **Sketch** - https://www.sketch.com/

## Current Status

⚠️ **Placeholder icons in use**

The app currently uses Vite's default SVG icon. Replace with custom designed icons before release.

## Generation Script

Once you have a master icon (1024x1024), use this command to generate all sizes:

```bash
# Using ImageMagick
for size in 16 32 128 256 512 1024; do
  convert master-icon.png -resize ${size}x${size} ${size}x${size}.png
done
```

## macOS .icns Generation

```bash
# Create iconset directory
mkdir Eidetic.iconset

# Generate all required sizes
sips -z 16 16     master-icon.png --out Eidetic.iconset/icon_16x16.png
sips -z 32 32     master-icon.png --out Eidetic.iconset/icon_16x16@2x.png
sips -z 32 32     master-icon.png --out Eidetic.iconset/icon_32x32.png
sips -z 64 64     master-icon.png --out Eidetic.iconset/icon_32x32@2x.png
sips -z 128 128   master-icon.png --out Eidetic.iconset/icon_128x128.png
sips -z 256 256   master-icon.png --out Eidetic.iconset/icon_128x128@2x.png
sips -z 256 256   master-icon.png --out Eidetic.iconset/icon_256x256.png
sips -z 512 512   master-icon.png --out Eidetic.iconset/icon_256x256@2x.png
sips -z 512 512   master-icon.png --out Eidetic.iconset/icon_512x512.png
sips -z 1024 1024 master-icon.png --out Eidetic.iconset/icon_512x512@2x.png

# Generate .icns
iconutil -c icns Eidetic.iconset -o src-tauri/icons/icon.icns
```
