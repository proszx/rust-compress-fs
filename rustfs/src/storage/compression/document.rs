//! Document compression strategy using system tools

use crate::storage::compression::strategy::CompressionStrategy;
use std::process::Stdio;
use tokio::process::Command;
use tracing::{info, error};

pub struct DocumentCompressionStrategy;

#[async_trait::async_trait]
impl CompressionStrategy for DocumentCompressionStrategy {
    async fn compress(&self, input_path: &str, output_path: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        info!("Compressing document file: {} -> {}", input_path, output_path);
        
        // For documents, we'll just copy them for now as a placeholder
        // In a real implementation, you might convert them to PDF or compress in other ways
        let output = Command::new("cp")
            .arg(input_path)
            .arg(output_path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await?;
            
        if output.status.success() {
            info!("Document processing successful: {} -> {}", input_path, output_path);
            Ok(())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            error!("Document processing failed for {}: {}", input_path, stderr);
            Err(format!("Document processing failed: {}", stderr).into())
        }
    }
}