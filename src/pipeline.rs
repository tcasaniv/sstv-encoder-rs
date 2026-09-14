//! High-level SSTV processing pipeline
//!
//! Provides automated image preprocessing (rescaling, color space adjustment),
//! SSTV encoding, and audio WAV generation.

use crate::encoder::{Encoder, ImageData};
use crate::error::{Result, SstvError};
use crate::modes::{ColorSpace, Mode};
use hound::{SampleFormat, WavSpec, WavWriter};
use image::{imageops, DynamicImage, ImageReader};
use std::path::Path;

/// Default audio sample rate in Hz (48000 Hz)
pub const DEFAULT_SAMPLE_RATE: u32 = 48000;

/// Preprocesa una imagen reescalándola a la resolución requerida por el modo SSTV
/// utilizando interpolación Lanczos3 de alta calidad y adaptando el espacio de color.
pub fn preprocess_image(img: &DynamicImage, mode: Mode) -> DynamicImage {
    let mode_impl = mode.get_impl();
    let (target_w, target_h) = mode_impl.resolution();

    // Reescalar a resolución exacta del modo
    let resized = if img.width() == target_w && img.height() == target_h {
        img.clone()
    } else {
        img.resize_exact(target_w, target_h, imageops::FilterType::Lanczos3)
    };

    // Adaptar espacio de color si el modo es en escala de grises
    if mode_impl.color_space() == ColorSpace::Grayscale {
        DynamicImage::ImageLuma8(resized.into_luma8())
    } else {
        DynamicImage::ImageRgb8(resized.into_rgb8())
    }
}

/// Abre una imagen desde disco y la preprocesa para el modo SSTV especificado.
pub fn load_and_preprocess_image<P: AsRef<Path>>(path: P, mode: Mode) -> Result<DynamicImage> {
    let path_ref = path.as_ref();
    let img = ImageReader::open(path_ref)
        .map_err(|e| SstvError::ImageError(format!("Error opening {}: {}", path_ref.display(), e)))?
        .decode()
        .map_err(|e| SstvError::ImageError(format!("Error decoding {}: {}", path_ref.display(), e)))?;

    Ok(preprocess_image(&img, mode))
}

/// Codifica una imagen a muestras de audio SSTV (PCM 16-bit).
///
/// Si las dimensiones no coinciden con las del modo, la imagen se reescala automáticamente.
pub fn encode_sstv(img: &DynamicImage, mode: Mode, sample_rate: u32) -> Result<Vec<i16>> {
    let preprocessed = preprocess_image(img, mode);
    let image_data = ImageData::from_dynamic_image(&preprocessed);

    let sr = if sample_rate == 0 { DEFAULT_SAMPLE_RATE } else { sample_rate };
    let mut encoder = Encoder::new(mode, sr)?;
    encoder.encode_i16(&image_data)
}

/// Guarda muestras de audio PCM mono de 16 bits en un archivo WAV.
pub fn save_wav<P: AsRef<Path>>(path: P, samples: &[i16], sample_rate: u32) -> Result<()> {
    let spec = WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 16,
        sample_format: SampleFormat::Int,
    };

    let mut writer = WavWriter::create(path, spec)?;
    for &sample in samples {
        writer.write_sample(sample)?;
    }
    writer.finalize()?;
    Ok(())
}

/// Pipeline completo SSTV:
/// 1. Carga la imagen de entrada desde disco.
/// 2. La preprocesa adaptándola a la resolución y formato del modo SSTV.
/// 3. Guarda opcionalmente la imagen preprocesada (ej. PNG o JPG).
/// 4. Codifica la imagen a señal de audio SSTV.
/// 5. Guarda opcionalmente el archivo de audio WAV.
pub fn process_sstv_pipeline<P: AsRef<Path>>(
    input_image_path: P,
    output_image_path: Option<P>,
    output_wav_path: Option<P>,
    mode: Mode,
    sample_rate: u32,
) -> Result<(DynamicImage, Vec<i16>)> {
    let preprocessed = load_and_preprocess_image(input_image_path, mode)?;

    if let Some(ref img_out) = output_image_path {
        preprocessed.save(img_out.as_ref())
            .map_err(|e| SstvError::ImageError(format!("Error saving SSTV image: {}", e)))?;
    }

    let sr = if sample_rate == 0 { DEFAULT_SAMPLE_RATE } else { sample_rate };
    let image_data = ImageData::from_dynamic_image(&preprocessed);
    let mut encoder = Encoder::new(mode, sr)?;
    let samples = encoder.encode_i16(&image_data)?;

    if let Some(ref wav_out) = output_wav_path {
        save_wav(wav_out.as_ref(), &samples, sr)?;
    }

    Ok((preprocessed, samples))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb, RgbImage};

    #[test]
    fn test_preprocess_rescaling() {
        let dummy = DynamicImage::ImageRgb8(RgbImage::from_pixel(1000, 800, Rgb([255, 0, 0])));
        let preprocessed = preprocess_image(&dummy, Mode::Martin1);

        assert_eq!(preprocessed.width(), 320);
        assert_eq!(preprocessed.height(), 256);
    }

    #[test]
    fn test_preprocess_bw_mode() {
        let dummy = DynamicImage::ImageRgb8(RgbImage::from_pixel(500, 500, Rgb([100, 150, 200])));
        let preprocessed = preprocess_image(&dummy, Mode::Bw8);

        assert_eq!(preprocessed.width(), 160);
        assert_eq!(preprocessed.height(), 120);
        assert!(matches!(preprocessed, DynamicImage::ImageLuma8(_)));
    }
}
