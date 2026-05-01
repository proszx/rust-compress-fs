//! Main compression module interface

use crate::storage::compression::strategy::{CompressionType, get_compression_strategy, init_ffmpeg};
use tracing::{info, warn};

/// Compress a file using the appropriate strategy based on file type
/// This function triggers compression based on file type and configured policies
pub async fn compress_file(input_path: &str, output_path: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    info!("Starting compression of file: {} -> {}", input_path, output_path);
    
    // Get compression policy from environment or config
    let compression_enabled = std::env::var("RUSTFS_COMPRESSION_ENABLED")
        .unwrap_or_else(|_| "false".to_string())
        .parse::<bool>()
        .unwrap_or(false);
        
    if !compression_enabled {
        info!("Compression is disabled, skipping compression for {}", input_path);
        return Ok(());
    }
    
    // Initialize FFmpeg
    init_ffmpeg()?;
    
    // Determine compression type based on file extension
    let compression_type = CompressionType::from_file_path(input_path).await;
    
    // Get the appropriate compression strategy
    if let Some(strategy) = get_compression_strategy(&compression_type) {
        strategy.compress(input_path, output_path).await
    } else {
        warn!("Unsupported file type for compression: {:?}", compression_type);
        Ok(())
    }
}