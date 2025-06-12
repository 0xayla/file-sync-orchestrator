use std::io::{Read, Write, Result as IoResult};
use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;

/// Compression level for file transfers
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CompressionLevel {
    None,
    Fast,
    Default,
    Best,
}

impl From<CompressionLevel> for Compression {
    fn from(level: CompressionLevel) -> Self {
        match level {
            CompressionLevel::None => Compression::none(),
            CompressionLevel::Fast => Compression::fast(),
            CompressionLevel::Default => Compression::default(),
            CompressionLevel::Best => Compression::best(),
        }
    }
}

/// Configuration for compression settings
#[derive(Debug, Clone)]
pub struct CompressionConfig {
    pub level: CompressionLevel,
    pub min_file_size: u64,
    pub excluded_extensions: Vec<String>,
}

impl Default for CompressionConfig {
    fn default() -> Self {
        Self {
            level: CompressionLevel::Default,
            min_file_size: 1024, // 1KB minimum
            excluded_extensions: vec![
                "zip".to_string(),
                "gz".to_string(),
                "7z".to_string(),
                "rar".to_string(),
                "jpg".to_string(),
                "jpeg".to_string(),
                "png".to_string(),
                "mp4".to_string(),
                "mp3".to_string(),
            ],
        }
    }
}

/// Compresses data using gzip compression
pub fn compress_data(data: &[u8], level: CompressionLevel) -> IoResult<Vec<u8>> {
    let mut encoder = GzEncoder::new(Vec::new(), level.into());
    encoder.write_all(data)?;
    encoder.finish()
}

/// Decompresses gzip-compressed data
pub fn decompress_data(compressed: &[u8]) -> IoResult<Vec<u8>> {
    let mut decoder = GzDecoder::new(compressed);
    let mut decompressed = Vec::new();
    decoder.read_to_end(&mut decompressed)?;
    Ok(decompressed)
}

/// Determines if a file should be compressed based on configuration
pub fn should_compress_file(file_path: &std::path::Path, file_size: u64, config: &CompressionConfig) -> bool {
    // Skip if compression is disabled
    if config.level == CompressionLevel::None {
        return false;
    }
    
    // Skip if file is too small
    if file_size < config.min_file_size {
        return false;
    }
    
    // Skip if file extension is excluded
    if let Some(extension) = file_path.extension() {
        if let Some(ext_str) = extension.to_str() {
            if config.excluded_extensions.contains(&ext_str.to_lowercase()) {
                return false;
            }
        }
    }
    
    true
}

/// Calculates compression ratio for reporting
pub fn compression_ratio(original_size: u64, compressed_size: u64) -> f64 {
    if original_size == 0 {
        return 0.0;
    }
    (original_size - compressed_size) as f64 / original_size as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    
    #[test]
    fn test_compression_decompression() {
        let data = b"Hello, world! This is a test string for compression.";
        let compressed = compress_data(data, CompressionLevel::Default).unwrap();
        let decompressed = decompress_data(&compressed).unwrap();
        
        assert_eq!(data, decompressed.as_slice());
    }
    
    #[test]
    fn test_should_compress_file() {
        let config = CompressionConfig::default();
        
        // Should compress large text file
        assert!(should_compress_file(Path::new("test.txt"), 2048, &config));
        
        // Should not compress small file
        assert!(!should_compress_file(Path::new("small.txt"), 512, &config));
        
        // Should not compress already compressed file
        assert!(!should_compress_file(Path::new("archive.zip"), 2048, &config));
        
        // Should not compress image
        assert!(!should_compress_file(Path::new("image.jpg"), 2048, &config));
    }
    
    #[test]
    fn test_compression_ratio() {
        assert_eq!(compression_ratio(1000, 500), 0.5);
        assert_eq!(compression_ratio(0, 0), 0.0);
        assert_eq!(compression_ratio(100, 150), -0.5); // Negative ratio for expansion
    }
}