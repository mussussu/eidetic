# ONNX Models Directory

This directory contains the ONNX models used for semantic search.

## Required Models

You'll need to download the CLIP ONNX models and place them here:

1. **CLIP Text Encoder** (`clip-text.onnx`)
2. **CLIP Image Encoder** (`clip-image.onnx`)

## Model Sources

CLIP models can be obtained from:
- [ONNX Model Zoo](https://github.com/onnx/models)
- Convert from PyTorch using `torch.onnx.export()`
- Pre-converted models from Hugging Face

## Model Files

Place the following files in this directory:
- `clip-text.onnx` - Text encoder model
- `clip-image.onnx` - Image encoder model
- `tokenizer.json` - Tokenizer configuration (optional)

**Note**: Model files are not included in the repository due to size. You'll need to download or convert them separately.
