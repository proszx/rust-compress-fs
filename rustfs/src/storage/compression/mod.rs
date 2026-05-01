//! Compression module for event-driven compression
//! This module handles file compression operations triggered by file upload events

mod strategy;
mod video;
mod image;
mod document;
mod main;
mod config;

pub use strategy::{CompressionStrategy, CompressionType, get_compression_strategy};
pub use video::VideoCompressionStrategy;
pub use image::ImageCompressionStrategy;
pub use document::DocumentCompressionStrategy;
pub use main::compress_file;
pub use config::{FileTypeConfig, load_file_type_config, get_compression_type_for_extension};