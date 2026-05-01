//! Compression strategy traits and types

use std::sync::OnceLock;
use tracing::{info, error};
use ffmpeg_next as ffmpeg;
use crate::storage::compression::config::{load_file_type_config, get_compression_type_for_extension};

/// Global FFmpeg instance initialized once
static FFMPEG_INIT: OnceLock<bool> = OnceLock::new();

/// Initialize FFmpeg globally once
pub fn init_ffmpeg() -> Result<(), ffmpeg::Error> {
    FFMPEG_INIT.get_or_init(|| {
        match ffmpeg::init() {
            Ok(()) => {
                info!("FFmpeg initialized successfully");
                true
            }
            Err(e) => {
                error!("Failed to initialize FFmpeg: {}", e);
                false
            }
        }
    });
    
    if *FFMPEG_INIT.get().unwrap() {
        Ok(())
    } else {
        Err(ffmpeg::Error::Other {
            errno: 1,
            msg: "FFmpeg initialization failed".to_string(),
        })
    }
}

/// Types of compression supported
#[derive(Debug, Clone, PartialEq)]
pub enum CompressionType {
    Video,
    Image,
    Document,
    Unknown,
}

impl CompressionType {
    /// Determine compression type based on file extension
    pub async fn from_file_path(file_path: &str) -> Self {
        let path = std::path::Path::new(file_path);
        if let Some(extension) = path.extension() {
            let ext = extension.to_string_lossy().to_lowercase();
            
            // Load configuration (in a real implementation, this would be cached)
            let config = load_file_type_config().await;
            let compression_type = get_compression_type_for_extension(&config, &ext);
            
            match compression_type.as_str() {
                "image" => CompressionType::Image,
                "video" => CompressionType::Video,
                "document" => CompressionType::Document,
                _ => CompressionType::Unknown,
            }
        } else {
            CompressionType::Unknown
        }
    }
}

/// Compression strategy trait
#[async_trait::async_trait]
pub trait CompressionStrategy: Send + Sync {
    /// Compress a file from input_path to output_path
    async fn compress(&self, input_path: &str, output_path: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
}

/// Get the appropriate compression strategy for a given file type
pub fn get_compression_strategy(compression_type: &CompressionType) -> Option<Box<dyn CompressionStrategy>> {
    match compression_type {
        CompressionType::Video => Some(Box::new(super::VideoCompressionStrategy)),
        CompressionType::Image => Some(Box::new(super::ImageCompressionStrategy)),
        CompressionType::Document => Some(Box::new(super::DocumentCompressionStrategy)),
        CompressionType::Unknown => None,
    }
}