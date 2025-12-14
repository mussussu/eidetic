#!/bin/bash
# Download CLIP ONNX models

MODELS_DIR="./models"
mkdir -p "$MODELS_DIR"

echo "Downloading CLIP ONNX models..."
echo ""

# Text encoder (converts search queries to embeddings)
echo "📥 Downloading text encoder..."
curl -L "https://huggingface.co/Xenova/clip-vit-base-patch32/resolve/main/onnx/text_model.onnx" \
  -o "$MODELS_DIR/clip_text.onnx"

echo ""
echo "📥 Downloading vision encoder..."
# Vision encoder (converts images to embeddings)
curl -L "https://huggingface.co/Xenova/clip-vit-base-patch32/resolve/main/onnx/vision_model.onnx" \
  -o "$MODELS_DIR/clip_vision.onnx"

echo ""
echo "📥 Downloading tokenizer..."
# Tokenizer
curl -L "https://huggingface.co/Xenova/clip-vit-base-patch32/resolve/main/tokenizer.json" \
  -o "$MODELS_DIR/tokenizer.json"

echo ""
echo "✅ Models downloaded to $MODELS_DIR"
echo ""
ls -lh "$MODELS_DIR"
