//! Compression configuration management
//! This module handles loading compression configurations from Nacos or other sources

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{info, warn};

/// Configuration for file type mappings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileTypeConfig {
    /// File extensions mapped to compression types
    pub file_types: HashMap<String, String>,
}

impl Default for FileTypeConfig {
    fn default() -> Self {
        let mut file_types = HashMap::new();
        // Default image types
        file_types.insert("jpg".to_string(), "image".to_string());
        file_types.insert("jpeg".to_string(), "image".to_string());
        file_types.insert("png".to_string(), "image".to_string());
        file_types.insert("gif".to_string(), "image".to_string());
        file_types.insert("bmp".to_string(), "image".to_string());
        file_types.insert("webp".to_string(), "image".to_string());
        
        // Default video types
        file_types.insert("mp4".to_string(), "video".to_string());
        file_types.insert("avi".to_string(), "video".to_string());
        file_types.insert("mov".to_string(), "video".to_string());
        file_types.insert("mkv".to_string(), "video".to_string());
        file_types.insert("wmv".to_string(), "video".to_string());
        file_types.insert("flv".to_string(), "video".to_string());
        
        // Default document types
        file_types.insert("doc".to_string(), "document".to_string());
        file_types.insert("docx".to_string(), "document".to_string());
        file_types.insert("xls".to_string(), "document".to_string());
        file_types.insert("xlsx".to_string(), "document".to_string());
        file_types.insert("ppt".to_string(), "document".to_string());
        file_types.insert("pptx".to_string(), "document".to_string());
        
        Self { file_types }
    }
}

/// Load file type configuration from Nacos or other configuration source
pub async fn load_file_type_config() -> FileTypeConfig {
    // In a real implementation, this would connect to Nacos or another config service
    // For now, we'll return the default configuration
    info!("Loading file type configuration from default settings");
    
    // TODO: Implement actual Nacos integration
    // This would involve:
    // 1. Connecting to Nacos server
    // 2. Fetching the configuration data
    // 3. Parsing it into FileTypeConfig
    // 4. Returning the parsed config
    
    FileTypeConfig::default()
}

/// Get compression type for a given file extension
pub fn get_compression_type_for_extension(config: &FileTypeConfig, extension: &str) -> String {
    config
        .file_types
        .get(extension)
        .cloned()
        .unwrap_or_else(|| {
            warn!("Unknown file extension '{}', treating as unknown type", extension);
            "unknown".to_string()
        })
}