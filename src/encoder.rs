//! Core SSTV encoder
//!
//! This module provides the main encoding functionality that combines
//! all components to encode an image into SSTV audio samples.

use crate::error::{Result, SstvError};
use crate::modes::{ColorSpace, LineData, Mode, RgbPixel, SSTVMode};
use crate::synthesizer::Synthesizer;
use crate::vis::{generate_complete_vis, tones_to_samples};
use image::{DynamicImage, GenericImageView, RgbImage};

/// Image data for encoding
#[derive(Debug, Clone)]
pub struct ImageData {
    /// Width in pixels
    pub width: u32,
    /// Height in pixels
    pub height: u32,
    /// RGB pixel data (row-major order)
    pub pixels: Vec<RgbPixel>,
}

impl ImageData {
    /// Create new image data
    pub fn new(width: u32, height: u32, pixels: Vec<RgbPixel>) -> Self {
        Self {
            width,
            height,
            pixels,
        }
    }

    /// Create from raw RGB bytes (3 bytes per pixel)
    pub fn from_rgb_bytes(width: u32, height: u32, bytes: &[u8]) -> Result<Self> {
        if bytes.len() != (width * height * 3) as usize {
            return Err(SstvError::EncodingError(format!(
                "Expected {} bytes, got {}",
                width * height * 3,
                bytes.len()
            )));
        }

        let pixels: Vec<RgbPixel> = bytes
            .chunks_exact(3)
            .map(|chunk| RgbPixel::new(chunk[0], chunk[1], chunk[2]))
            .collect();

        Ok(Self::new(width, height, pixels))
    }

    /// Create from raw RGBA bytes (4 bytes per pixel, alpha is ignored)
    pub fn from_rgba_bytes(width: u32, height: u32, bytes: &[u8]) -> Result<Self> {
        if bytes.len() != (width * height * 4) as usize {
            return Err(SstvError::EncodingError(format!(
                "Expected {} bytes, got {}",
                width * height * 4,
                bytes.len()
            )));
        }

        let pixels: Vec<RgbPixel> = bytes
            .chunks_exact(4)
            .map(|chunk| RgbPixel::new(chunk[0], chunk[1], chunk[2]))
            .collect();

        Ok(Self::new(width, height, pixels))
    }

    /// Create from a DynamicImage
    pub fn from_dynamic_image(img: &DynamicImage) -> Self {
        let (width, height) = img.dimensions();
        let rgb = img.to_rgb8();
        let pixels: Vec<RgbPixel> = rgb
            .pixels()
            .map(|p| RgbPixel::new(p[0], p[1], p[2]))
            .collect();

        Self::new(width, height, pixels)
    }

    /// Convert into DynamicImage (RgbImage)
    pub fn to_dynamic_image(&self) -> DynamicImage {
        let mut img = RgbImage::new(self.width, self.height);
        for y in 0..self.height {
            for x in 0..self.width {
                let idx = (y * self.width + x) as usize;
                let p = self.pixels[idx];
                img.put_pixel(x, y, image::Rgb([p.r, p.g, p.b]));
            }
        }
        DynamicImage::ImageRgb8(img)
    }

    /// Get a line of pixel data
    pub fn get_line(&self, line_num: u32) -> LineData {
        let start = (line_num * self.width) as usize;
        let end = start + self.width as usize;
        LineData::new(self.pixels[start..end].to_vec())
    }
}

/// SSTV Encoder
pub struct Encoder {
    /// The SSTV mode to use
    mode: Box<dyn SSTVMode>,
    /// Audio sample rate
    sample_rate: u32,
    /// FM Synthesizer
    synthesizer: Synthesizer,
}

impl Encoder {
    /// Create a new encoder for the specified mode
    pub fn new(mode: Mode, sample_rate: u32) -> Result<Self> {
        if sample_rate == 0 {
            return Err(SstvError::InvalidSampleRate(sample_rate));
        }

        Ok(Self {
            mode: mode.get_impl(),
            sample_rate,
            synthesizer: Synthesizer::new(sample_rate),
        })
    }

    /// Get the mode being used
    pub fn mode(&self) -> &dyn SSTVMode {
        self.mode.as_ref()
    }

    /// Get the sample rate
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Get the expected image resolution for this mode
    pub fn expected_resolution(&self) -> (u32, u32) {
        self.mode.resolution()
    }

    /// Encode an image to audio samples (f64)
    ///
    /// The image must match the mode's expected resolution.
    /// Returns audio samples as f64 values (can be converted to i16 or f32).
    pub fn encode(&mut self, image: &ImageData) -> Result<Vec<f64>> {
        let (expected_width, expected_height) = self.mode.resolution();

        if image.width != expected_width || image.height != expected_height {
            return Err(SstvError::DimensionMismatch {
                expected_width,
                expected_height,
                actual_width: image.width,
                actual_height: image.height,
            });
        }

        self.synthesizer.reset();
        let mut samples = Vec::new();

        // Generate VIS code and preamble
        let vis_tones = generate_complete_vis(self.mode.vis_code());
        samples.extend(tones_to_samples(&mut self.synthesizer, &vis_tones));

        // Encode image lines
        let color_space = self.mode.color_space();
        let display_lines = expected_height;

        match color_space {
            ColorSpace::Rgb => {
                // RGB modes: encode each line individually
                for line_num in 0..display_lines {
                    let line_data = image.get_line(line_num);
                    let line_tones = self.mode.encode_line(&line_data, line_num);
                    samples.extend(tones_to_samples(&mut self.synthesizer, &line_tones));
                }
            }
            ColorSpace::Yuv => {
                // YUV modes - check for 2-line interleaving
                if self.mode.uses_line_pairs() {
                    // 2-line interleaving (PD modes, Robot 36)
                    let num_pairs = display_lines / 2;
                    for pair_num in 0..num_pairs {
                        let even_line_num = pair_num * 2;
                        let odd_line_num = pair_num * 2 + 1;
                        
                        let even_line = image.get_line(even_line_num);
                        let odd_line = image.get_line(odd_line_num);
                        
                        let pair_tones = self.mode.encode_line_pair(&even_line, &odd_line, even_line_num);
                        samples.extend(tones_to_samples(&mut self.synthesizer, &pair_tones));
                    }
                } else {
                    // No interleaving (like Robot 72)
                    for line_num in 0..display_lines {
                        let line_data = image.get_line(line_num);
                        let line_tones = self.mode.encode_line(&line_data, line_num);
                        samples.extend(tones_to_samples(&mut self.synthesizer, &line_tones));
                    }
                }
            }
            ColorSpace::Grayscale => {
                // Grayscale modes: single channel per line
                for line_num in 0..display_lines {
                    let line_data = image.get_line(line_num);
                    let line_tones = self.mode.encode_line(&line_data, line_num);
                    samples.extend(tones_to_samples(&mut self.synthesizer, &line_tones));
                }
            }
        }

        Ok(samples)
    }

    /// Encode directly to 16-bit PCM samples
    pub fn encode_i16(&mut self, image: &ImageData) -> Result<Vec<i16>> {
        let f64_samples = self.encode(image)?;
        Ok(Self::samples_to_i16(&f64_samples))
    }

    /// Convert f64 samples to i16 for WAV output
    pub fn samples_to_i16(samples: &[f64]) -> Vec<i16> {
        samples
            .iter()
            .map(|&s| {
                let clamped = s.clamp(-32768.0, 32767.0);
                clamped as i16
            })
            .collect()
    }

    /// Convert f64 samples to f32 normalized (-1.0 to 1.0)
    pub fn samples_to_f32(samples: &[f64]) -> Vec<f32> {
        samples
            .iter()
            .map(|&s| {
                (s / 32768.0) as f32
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_image(width: u32, height: u32) -> ImageData {
        let pixels: Vec<RgbPixel> = (0..(width * height))
            .map(|i| RgbPixel::new((i % 256) as u8, 128, 64))
            .collect();
        ImageData::new(width, height, pixels)
    }

    #[test]
    fn test_encoder_creation() {
        let encoder = Encoder::new(Mode::Martin1, 48000).unwrap();
        assert_eq!(encoder.sample_rate(), 48000);
        assert_eq!(encoder.expected_resolution(), (320, 256));
    }

    #[test]
    fn test_dimension_mismatch() {
        let mut encoder = Encoder::new(Mode::Martin1, 48000).unwrap();
        let image = create_test_image(640, 480);
        let result = encoder.encode(&image);
        assert!(matches!(result, Err(SstvError::DimensionMismatch { .. })));
    }

    #[test]
    fn test_samples_to_i16() {
        let samples = vec![0.0, 16000.0, -16000.0, 32767.0, -32768.0];
        let i16_samples = Encoder::samples_to_i16(&samples);
        
        assert_eq!(i16_samples[0], 0);
        assert_eq!(i16_samples[1], 16000);
        assert_eq!(i16_samples[2], -16000);
        assert_eq!(i16_samples[3], 32767);
        assert_eq!(i16_samples[4], -32768);
    }
}
