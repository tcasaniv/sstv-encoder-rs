//! Error types for the SSTV library

use thiserror::Error;

/// Errors that can occur during SSTV encoding or processing
#[derive(Error, Debug)]
pub enum SstvError {
    /// Image dimensions don't match the mode requirements
    #[error("Image dimensions {actual_width}x{actual_height} don't match mode requirements {expected_width}x{expected_height}")]
    DimensionMismatch {
        expected_width: u32,
        expected_height: u32,
        actual_width: u32,
        actual_height: u32,
    },

    /// Invalid sample rate
    #[error("Invalid sample rate: {0}. Must be positive.")]
    InvalidSampleRate(u32),

    /// Invalid pixel value
    #[error("Invalid pixel value: {0}")]
    InvalidPixel(u8),

    /// Invalid mode name
    #[error("Unknown SSTV mode: '{0}'")]
    UnknownMode(String),

    /// Invalid VIS code
    #[error("Invalid VIS code: {0:#04x}")]
    InvalidVisCode(u8),

    /// Image processing / IO error
    #[error("Image error: {0}")]
    ImageError(String),

    /// WAV encoding / hound error
    #[error("WAV error: {0}")]
    WavError(String),

    /// Encoding error
    #[error("Encoding error: {0}")]
    EncodingError(String),

    /// Internal error
    #[error("Internal error: {0}")]
    InternalError(String),
}

impl From<image::ImageError> for SstvError {
    fn from(err: image::ImageError) -> Self {
        SstvError::ImageError(err.to_string())
    }
}

impl From<hound::Error> for SstvError {
    fn from(err: hound::Error) -> Self {
        SstvError::WavError(err.to_string())
    }
}

impl From<std::io::Error> for SstvError {
    fn from(err: std::io::Error) -> Self {
        SstvError::EncodingError(err.to_string())
    }
}

/// Result type alias for SSTV operations
pub type Result<T> = std::result::Result<T, SstvError>;
