use anyhow::{Context, Result};
use image::DynamicImage;
use ndarray::{Array, Array4};
use ort::{
    session::Session,
    session::builder::GraphOptimizationLevel,
    value::Value,
};
use std::path::Path;
use std::sync::Mutex;
use tokenizers::Tokenizer;

/// CLIP model for encoding images and text into vector embeddings
///
/// Uses ONNX Runtime to run CLIP ViT-B/32 models for semantic search
pub struct ClipModel {
    /// Vision model session (image encoder)
    vision_session: Option<Mutex<Session>>,
    /// Text model session (text encoder)
    text_session: Option<Mutex<Session>>,
    /// Tokenizer for text encoding
    tokenizer: Option<Tokenizer>,
    /// Model loaded status
    initialized: bool,
}

impl ClipModel {
    /// Create a new CLIP model instance
    ///
    /// # Arguments
    /// * `models_dir` - Optional directory containing ONNX model files
    ///
    /// # Expected files in models_dir:
    /// - `clip_vision.onnx` - ViT-B/32 image encoder
    /// - `clip_text.onnx` - Text encoder
    /// - `tokenizer.json` - CLIP tokenizer
    pub fn new(models_dir: Option<&str>) -> Result<Self> {
        println!("[CLIP] Initializing CLIP model...");

        if let Some(dir) = models_dir {
            let vision_path = format!("{}/clip_vision.onnx", dir);
            let text_path = format!("{}/clip_text.onnx", dir);
            let tokenizer_path = format!("{}/tokenizer.json", dir);

            // Check if all required files exist
            let vision_exists = Path::new(&vision_path).exists();
            let text_exists = Path::new(&text_path).exists();
            let tokenizer_exists = Path::new(&tokenizer_path).exists();

            if vision_exists && text_exists && tokenizer_exists {
                println!("[CLIP] Loading ONNX models from: {}", dir);

                // Load vision model
                println!("[CLIP] Loading vision model...");
                let vision_session = Session::builder()?
                    .with_optimization_level(GraphOptimizationLevel::Level3)?
                    .with_intra_threads(4)?
                    .commit_from_file(&vision_path)
                    .context("Failed to load vision model")?;

                // Load text model
                println!("[CLIP] Loading text model...");
                let text_session = Session::builder()?
                    .with_optimization_level(GraphOptimizationLevel::Level3)?
                    .with_intra_threads(4)?
                    .commit_from_file(&text_path)
                    .context("Failed to load text model")?;

                // Load tokenizer
                println!("[CLIP] Loading tokenizer...");
                let tokenizer = Tokenizer::from_file(&tokenizer_path)
                    .map_err(|e| anyhow::anyhow!("Failed to load tokenizer: {}", e))?;

                println!("[CLIP] ✅ All models loaded successfully!");

                Ok(ClipModel {
                    vision_session: Some(Mutex::new(vision_session)),
                    text_session: Some(Mutex::new(text_session)),
                    tokenizer: Some(tokenizer),
                    initialized: true,
                })
            } else {
                println!("[CLIP] ⚠️  ONNX models not found in: {}", dir);
                println!("[CLIP] Expected files:");
                println!("[CLIP]   - {}", vision_path);
                println!("[CLIP]   - {}", text_path);
                println!("[CLIP]   - {}", tokenizer_path);
                println!("[CLIP] Run './download_models.sh' to download models");

                Ok(ClipModel {
                    vision_session: None,
                    text_session: None,
                    tokenizer: None,
                    initialized: false,
                })
            }
        } else {
            println!("[CLIP] No models directory provided - model not initialized");
            Ok(ClipModel {
                vision_session: None,
                text_session: None,
                tokenizer: None,
                initialized: false,
            })
        }
    }

    /// Encode an image into a 512-dimensional vector embedding
    ///
    /// # Arguments
    /// * `image_path` - Path to the image file
    ///
    /// # Returns
    /// A 512-dimensional vector representing the image in CLIP's embedding space
    pub fn encode_image(&self, image_path: &str) -> Result<Vec<f32>> {
        if !self.initialized {
            let err = "CLIP model not initialized. Please load models first.";
            eprintln!("[CLIP] ERROR: {}", err);
            anyhow::bail!(err);
        }

        println!("[CLIP] Encoding image: {}", image_path);

        // Check if file exists
        if !std::path::Path::new(image_path).exists() {
            let err = format!("Image file not found: {}", image_path);
            eprintln!("[CLIP] ERROR: {}", err);
            anyhow::bail!(err);
        }

        // Load and preprocess image
        let img = match image::open(image_path) {
            Ok(img) => {
                println!("[CLIP] ✓ Image loaded: {}x{}", img.width(), img.height());
                img
            }
            Err(e) => {
                eprintln!("[CLIP] ERROR: Failed to load image {}: {}", image_path, e);
                return Err(anyhow::anyhow!("Failed to load image {}: {}", image_path, e));
            }
        };

        let preprocessed = match self.preprocess_image(&img) {
            Ok(p) => {
                println!("[CLIP] ✓ Image preprocessed to 224x224");
                p
            }
            Err(e) => {
                eprintln!("[CLIP] ERROR: Failed to preprocess image: {}", e);
                return Err(e);
            }
        };

        // Run inference
        let vision_session_mutex = self.vision_session.as_ref().unwrap();
        let mut vision_session = vision_session_mutex.lock().unwrap();

        let input_value = match Value::from_array(preprocessed) {
            Ok(v) => {
                println!("[CLIP] ✓ Input tensor created");
                v
            }
            Err(e) => {
                eprintln!("[CLIP] ERROR: Failed to create input tensor: {}", e);
                return Err(anyhow::anyhow!("Failed to create input tensor: {}", e));
            }
        };

        let outputs = match vision_session.run([(&input_value).into()]) {
            Ok(outputs) => {
                println!("[CLIP] ✓ ONNX inference successful");
                outputs
            }
            Err(e) => {
                eprintln!("[CLIP] ERROR: ONNX inference failed: {}", e);
                return Err(anyhow::anyhow!("ONNX inference failed: {}", e));
            }
        };

        // Extract embedding from output (returns (&Shape, &[f32]))
        let (_shape, embedding_data) = outputs[0]
            .try_extract_tensor::<f32>()?;

        // Convert to Vec<f32> and normalize
        let mut embedding: Vec<f32> = embedding_data.to_vec();
        normalize_vector(&mut embedding);

        println!("[CLIP] ✅ Image encoded to {}-dim vector", embedding.len());
        Ok(embedding)
    }

    /// Encode text into a 512-dimensional vector embedding
    ///
    /// # Arguments
    /// * `text` - Text string to encode (e.g., search query)
    ///
    /// # Returns
    /// A 512-dimensional vector representing the text in CLIP's embedding space
    pub fn encode_text(&self, text: &str) -> Result<Vec<f32>> {
        if !self.initialized {
            anyhow::bail!("CLIP model not initialized. Please load models first.");
        }

        if text.is_empty() {
            anyhow::bail!("Cannot encode empty text");
        }

        println!("[CLIP] Encoding text: \"{}\"", text);

        // Tokenize text
        let tokenizer = self.tokenizer.as_ref().unwrap();
        let encoding = tokenizer.encode(text, true)
            .map_err(|e| anyhow::anyhow!("Tokenization failed: {}", e))?;

        // Get input IDs and pad/truncate to 77 tokens (CLIP's context length)
        let mut input_ids = encoding.get_ids().to_vec();
        const CONTEXT_LENGTH: usize = 77;

        if input_ids.len() > CONTEXT_LENGTH {
            input_ids.truncate(CONTEXT_LENGTH);
        } else {
            input_ids.resize(CONTEXT_LENGTH, 0); // Pad with 0
        }

        // Convert to ndarray
        let input_ids_i64: Vec<i64> = input_ids.iter().map(|&x| x as i64).collect();
        let input_array = Array::from_shape_vec((1, CONTEXT_LENGTH), input_ids_i64)?;

        // Run inference
        let text_session_mutex = self.text_session.as_ref().unwrap();
        let mut text_session = text_session_mutex.lock().unwrap();
        let input_value = Value::from_array(input_array)?;
        let outputs = text_session.run([(&input_value).into()])
            .context("Failed to run text model inference")?;

        // Extract embedding from output (returns (&Shape, &[f32]))
        let (_shape, embedding_data) = outputs[0]
            .try_extract_tensor::<f32>()?;

        // Convert to Vec<f32> and normalize
        let mut embedding: Vec<f32> = embedding_data.to_vec();
        normalize_vector(&mut embedding);

        println!("[CLIP] ✅ Text encoded to {}-dim vector", embedding.len());
        Ok(embedding)
    }

    /// Check if the model is properly initialized with ONNX models
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }

    /// Preprocess an image for CLIP input
    ///
    /// Steps:
    /// 1. Resize to 224x224 using bicubic interpolation
    /// 2. Convert to RGB
    /// 3. Normalize pixels to [0, 1] range
    /// 4. Apply CLIP normalization: (pixel - mean) / std
    /// 5. Convert to NCHW format (batch, channels, height, width)
    fn preprocess_image(&self, img: &DynamicImage) -> Result<Array4<f32>> {
        // Resize to 224x224 (CLIP's expected input size)
        let resized = img.resize_exact(224, 224, image::imageops::FilterType::CatmullRom);
        let rgb_img = resized.to_rgb8();

        // CLIP normalization constants (ImageNet statistics)
        let mean = [0.48145466_f32, 0.4578275_f32, 0.40821073_f32];
        let std = [0.26862954_f32, 0.26130258_f32, 0.27577711_f32];

        // Prepare output tensor in NCHW format (1, 3, 224, 224)
        let mut pixels = Array4::<f32>::zeros((1, 3, 224, 224));

        for c in 0..3 {
            for y in 0..224 {
                for x in 0..224 {
                    let pixel = rgb_img.get_pixel(x, y);
                    let value = pixel[c] as f32 / 255.0; // Normalize to [0, 1]
                    let normalized = (value - mean[c]) / std[c];
                    pixels[[0, c, y as usize, x as usize]] = normalized;
                }
            }
        }

        Ok(pixels)
    }
}

/// Normalize a vector to unit length (L2 normalization)
fn normalize_vector(vec: &mut [f32]) {
    let magnitude: f32 = vec.iter().map(|x| x * x).sum::<f32>().sqrt();
    if magnitude > 0.0 {
        for x in vec.iter_mut() {
            *x /= magnitude;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clip_model_creation() {
        let model = ClipModel::new(None).unwrap();
        assert!(!model.is_initialized());
    }

    #[test]
    fn test_normalize_vector() {
        let mut vec = vec![3.0, 4.0];
        normalize_vector(&mut vec);

        // Should be normalized to unit length
        let magnitude: f32 = vec.iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!((magnitude - 1.0).abs() < 0.0001);

        // Values should be 0.6 and 0.8
        assert!((vec[0] - 0.6).abs() < 0.0001);
        assert!((vec[1] - 0.8).abs() < 0.0001);
    }
}
