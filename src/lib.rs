//! sstv_encoder - High-performance SSTV (Slow Scan Television) encoder in Rust
//!
//! Compatible with QSSTV and standard SSTV decoders. Supports:
//! - Martin: Martin 1, Martin 2
//! - Scottie: Scottie 1, Scottie 2, Scottie DX
//! - Robot: Robot 36, Robot 72
//! - PD: PD 120, PD 180, PD 290
//! - Black & White: BW 8, BW 12
//!
//! # Example
//!
//! ```no_run
//! use sstv_encoder::{process_sstv_pipeline, Mode};
//!
//! let (img, samples) = process_sstv_pipeline(
//!     "input.png",
//!     Some("preprocessed_sstv.png"),
//!     Some("sstv_audio.wav"),
//!     Mode::Martin1,
//!     48000,
//! ).unwrap();
//!
//! println!("Generated {} audio samples, image size: {}x{}",
//!     samples.len(), img.width(), img.height());
//! ```

pub mod constants;
pub mod encoder;
pub mod error;
pub mod modes;
pub mod pipeline;
pub mod synthesizer;
pub mod vis;

// Re-export main types and functions
pub use constants::*;
pub use encoder::{Encoder, ImageData};
pub use error::{Result, SstvError};
pub use modes::{ColorSpace, LineData, Mode, RgbPixel, SSTVMode, YuvPixel};
pub use pipeline::*;
pub use synthesizer::{Synthesizer, Tone};

use image::DynamicImage;

// -------------------------------------------------------------
// Interfaz C-ABI (para librerías dinámicas .dll / .so / FFI C)
// -------------------------------------------------------------
use std::ffi::CStr;
use std::os::raw::c_char;

/// Procesa una imagen de entrada, preprocesa al modo SSTV, y genera opcionalmente
/// la imagen preprocesada y el archivo WAV de audio SSTV.
///
/// Retorna 0 en caso de éxito, valores negativos en caso de error:
/// -1: Punteros nulos requeridos
/// -2: Cadena UTF-8 inválida
/// -3: Modo SSTV desconocido
/// -4: Error durante el procesamiento o escritura
#[no_mangle]
pub unsafe extern "C" fn sstv_process_files(
    input_path: *const c_char,
    out_image_path: *const c_char,
    out_wav_path: *const c_char,
    mode_str: *const c_char,
    sample_rate: u32,
) -> i32 {
    if input_path.is_null() {
        return -1;
    }

    let in_str = match CStr::from_ptr(input_path).to_str() {
        Ok(s) => s,
        Err(_) => return -2,
    };

    let out_img = if !out_image_path.is_null() {
        match CStr::from_ptr(out_image_path).to_str() {
            Ok(s) if !s.is_empty() => Some(s),
            _ => None,
        }
    } else {
        None
    };

    let out_wav = if !out_wav_path.is_null() {
        match CStr::from_ptr(out_wav_path).to_str() {
            Ok(s) if !s.is_empty() => Some(s),
            _ => None,
        }
    } else {
        None
    };

    let mode = if !mode_str.is_null() {
        let m_str = match CStr::from_ptr(mode_str).to_str() {
            Ok(s) => s,
            Err(_) => return -2,
        };
        match Mode::from_str(m_str) {
            Some(m) => m,
            None => return -3,
        }
    } else {
        Mode::Martin1
    };

    let sr = if sample_rate == 0 { DEFAULT_SAMPLE_RATE } else { sample_rate };

    match process_sstv_pipeline(in_str, out_img, out_wav, mode, sr) {
        Ok(_) => 0,
        Err(_) => -4,
    }
}

/// Obtiene la resolución requerida para un modo SSTV.
/// Retorna 0 en éxito, -1 en punteros nulos, -3 si modo desconocido.
#[no_mangle]
pub unsafe extern "C" fn sstv_get_mode_resolution(
    mode_str: *const c_char,
    out_width: *mut u32,
    out_height: *mut u32,
) -> i32 {
    if mode_str.is_null() || out_width.is_null() || out_height.is_null() {
        return -1;
    }

    let m_str = match CStr::from_ptr(mode_str).to_str() {
        Ok(s) => s,
        Err(_) => return -2,
    };

    let mode = match Mode::from_str(m_str) {
        Some(m) => m,
        None => return -3,
    };

    let (w, h) = mode.get_impl().resolution();
    *out_width = w;
    *out_height = h;
    0
}

/// Obtiene el tiempo de transmisión en segundos para un modo SSTV dado.
/// Retorna el tiempo en segundos, o -1.0 si modo desconocido o error.
#[no_mangle]
pub unsafe extern "C" fn sstv_get_mode_transmission_time(mode_str: *const c_char) -> f64 {
    if mode_str.is_null() {
        return -1.0;
    }

    let m_str = match CStr::from_ptr(mode_str).to_str() {
        Ok(s) => s,
        Err(_) => return -1.0,
    };

    let mode = match Mode::from_str(m_str) {
        Some(m) => m,
        None => return -1.0,
    };

    mode.get_impl().image_time()
}

/// Codifica un búfer de píxeles RGB (3 bytes por pixel) en muestras PCM 16-bit.
/// El puntero retornado en `out_samples` debe ser liberado con `sstv_free_samples`.
#[no_mangle]
pub unsafe extern "C" fn sstv_encode_rgb_buffer(
    width: u32,
    height: u32,
    rgb_data: *const u8,
    mode_str: *const c_char,
    sample_rate: u32,
    out_samples: *mut *mut i16,
    out_samples_len: *mut usize,
) -> i32 {
    if rgb_data.is_null() || out_samples.is_null() || out_samples_len.is_null() {
        return -1;
    }

    let mode = if !mode_str.is_null() {
        let m_str = match CStr::from_ptr(mode_str).to_str() {
            Ok(s) => s,
            Err(_) => return -2,
        };
        match Mode::from_str(m_str) {
            Some(m) => m,
            None => return -3,
        }
    } else {
        Mode::Martin1
    };

    let total_bytes = (width * height * 3) as usize;
    let slice = std::slice::from_raw_parts(rgb_data, total_bytes);

    let rgb_img = match image::RgbImage::from_raw(width, height, slice.to_vec()) {
        Some(img) => DynamicImage::ImageRgb8(img),
        None => return -4,
    };

    let sr = if sample_rate == 0 { DEFAULT_SAMPLE_RATE } else { sample_rate };
    match encode_sstv(&rgb_img, mode, sr) {
        Ok(samples) => {
            let mut boxed = samples.into_boxed_slice();
            *out_samples_len = boxed.len();
            *out_samples = boxed.as_mut_ptr();
            std::mem::forget(boxed);
            0
        }
        Err(_) => -4,
    }
}

/// Libera la memoria de las muestras asignadas por `sstv_encode_rgb_buffer`.
#[no_mangle]
pub unsafe extern "C" fn sstv_free_samples(ptr: *mut i16, len: usize) {
    if !ptr.is_null() && len > 0 {
        let _ = Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len));
    }
}

// -------------------------------------------------------------
// Interfaz WebAssembly (wasm-bindgen)
// -------------------------------------------------------------
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub struct SstvWasmResult {
    width: u32,
    height: u32,
    image_png: Vec<u8>,
    audio_samples: Vec<i16>,
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
impl SstvWasmResult {
    #[wasm_bindgen(getter)]
    pub fn width(&self) -> u32 {
        self.width
    }

    #[wasm_bindgen(getter)]
    pub fn height(&self) -> u32 {
        self.height
    }

    #[wasm_bindgen(getter)]
    pub fn image_png(&self) -> Vec<u8> {
        self.image_png.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn audio_samples(&self) -> Vec<i16> {
        self.audio_samples.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn samples_len(&self) -> usize {
        self.audio_samples.len()
    }
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub fn process_sstv_wasm(
    img_bytes: &[u8],
    mode_str: Option<String>,
    sample_rate: Option<u32>,
) -> std::result::Result<SstvWasmResult, JsValue> {
    let mode = if let Some(ref s) = mode_str {
        Mode::from_str(s).unwrap_or(Mode::Martin1)
    } else {
        Mode::Martin1
    };

    let img = image::load_from_memory(img_bytes)
        .map_err(|e| JsValue::from_str(&format!("Error decodificando imagen: {}", e)))?;

    let preprocessed = preprocess_image(&img, mode);
    let (target_w, target_h) = (preprocessed.width(), preprocessed.height());

    let mut png_bytes = Vec::new();
    preprocessed
        .write_to(
            &mut std::io::Cursor::new(&mut png_bytes),
            image::ImageFormat::Png,
        )
        .map_err(|e| JsValue::from_str(&format!("Error codificando PNG preprocesado: {}", e)))?;

    let sr = sample_rate.unwrap_or(DEFAULT_SAMPLE_RATE);
    let image_data = ImageData::from_dynamic_image(&preprocessed);
    let mut encoder = Encoder::new(mode, sr)
        .map_err(|e| JsValue::from_str(&format!("Error creando encoder: {}", e)))?;

    let samples = encoder
        .encode_i16(&image_data)
        .map_err(|e| JsValue::from_str(&format!("Error codificando SSTV: {}", e)))?;

    Ok(SstvWasmResult {
        width: target_w,
        height: target_h,
        image_png: png_bytes,
        audio_samples: samples,
    })
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub fn get_available_modes_wasm() -> Vec<JsValue> {
    Mode::all()
        .iter()
        .map(|m| JsValue::from_str(&m.to_string()))
        .collect()
}
