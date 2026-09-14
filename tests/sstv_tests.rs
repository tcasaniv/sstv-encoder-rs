use image::{DynamicImage, Rgb, RgbImage};
use sstv_encoder::{
    encode_sstv, preprocess_image, process_sstv_pipeline,
    Mode,
};
use std::ffi::CString;

#[test]
fn test_all_modes_metadata() {
    let all_modes = Mode::all();
    assert_eq!(all_modes.len(), 12);

    for &mode in all_modes {
        let impl_ = mode.get_impl();
        let (w, h) = impl_.resolution();
        assert!(w > 0 && h > 0, "Mode {} has invalid resolution", impl_.name());
        assert!(impl_.image_time() > 0.0, "Mode {} has invalid image time", impl_.name());
        assert!(impl_.vis_code() > 0, "Mode {} has invalid VIS code", impl_.name());
    }
}

#[test]
fn test_mode_parsing() {
    assert_eq!(Mode::from_str("martin1"), Some(Mode::Martin1));
    assert_eq!(Mode::from_str("M1"), Some(Mode::Martin1));
    assert_eq!(Mode::from_str("Martin 1"), Some(Mode::Martin1));
    assert_eq!(Mode::from_str("martin-1"), Some(Mode::Martin1));

    assert_eq!(Mode::from_str("scottie1"), Some(Mode::Scottie1));
    assert_eq!(Mode::from_str("S1"), Some(Mode::Scottie1));
    assert_eq!(Mode::from_str("scottiedx"), Some(Mode::ScottieDx));
    assert_eq!(Mode::from_str("sdx"), Some(Mode::ScottieDx));

    assert_eq!(Mode::from_str("robot36"), Some(Mode::Robot36));
    assert_eq!(Mode::from_str("r36"), Some(Mode::Robot36));
    assert_eq!(Mode::from_str("robot72"), Some(Mode::Robot72));

    assert_eq!(Mode::from_str("pd120"), Some(Mode::Pd120));
    assert_eq!(Mode::from_str("pd180"), Some(Mode::Pd180));
    assert_eq!(Mode::from_str("pd290"), Some(Mode::Pd290));

    assert_eq!(Mode::from_str("bw8"), Some(Mode::Bw8));
    assert_eq!(Mode::from_str("bw12"), Some(Mode::Bw12));

    assert_eq!(Mode::from_str("invalid_mode"), None);
}

#[test]
fn test_image_preprocessing() {
    // Imagen grande de 1920x1080
    let big_img = DynamicImage::ImageRgb8(RgbImage::from_pixel(1920, 1080, Rgb([120, 200, 50])));

    // Preprocesar para Martin 1 (320x256)
    let preproc_m1 = preprocess_image(&big_img, Mode::Martin1);
    assert_eq!(preproc_m1.width(), 320);
    assert_eq!(preproc_m1.height(), 256);
    assert!(matches!(preproc_m1, DynamicImage::ImageRgb8(_)));

    // Preprocesar para PD 120 (640x496)
    let preproc_pd = preprocess_image(&big_img, Mode::Pd120);
    assert_eq!(preproc_pd.width(), 640);
    assert_eq!(preproc_pd.height(), 496);

    // Preprocesar para BW 8 (160x120 Grayscale)
    let preproc_bw = preprocess_image(&big_img, Mode::Bw8);
    assert_eq!(preproc_bw.width(), 160);
    assert_eq!(preproc_bw.height(), 120);
    assert!(matches!(preproc_bw, DynamicImage::ImageLuma8(_)));
}

#[test]
fn test_encode_fast_bw8() {
    let test_img = DynamicImage::ImageRgb8(RgbImage::from_pixel(160, 120, Rgb([128, 128, 128])));
    let samples = encode_sstv(&test_img, Mode::Bw8, 11025).expect("Encoding failed");

    // BW8 es ~8.03 s + ~1.7s de cabecera VIS = ~9.7 s a 11025 Hz -> ~100k - 110k muestras
    assert!(
        samples.len() > 90_000 && samples.len() < 130_000,
        "Unexpected sample count: {}",
        samples.len()
    );

    // Verificar que las muestras no sean todas cero
    let non_zero = samples.iter().any(|&s| s != 0);
    assert!(non_zero, "Audio samples should contain signal");
}

#[test]
fn test_encode_robot36() {
    let test_img = DynamicImage::ImageRgb8(RgbImage::from_pixel(320, 240, Rgb([200, 50, 80])));
    let samples = encode_sstv(&test_img, Mode::Robot36, 11025).expect("Encoding failed");

    // Robot 36 es ~36 s + ~1.7s VIS = ~37.7 s a 11025 Hz -> ~400k muestras
    assert!(
        samples.len() > 350_000 && samples.len() < 450_000,
        "Unexpected sample count: {}",
        samples.len()
    );
}

#[test]
fn test_pipeline_and_wav_generation() {
    let temp_dir = std::env::temp_dir();
    let input_path = temp_dir.join("test_sstv_input.png");
    let out_img_path = temp_dir.join("test_sstv_preprocessed.png");
    let out_wav_path = temp_dir.join("test_sstv_audio.wav");

    // Crear y guardar imagen de prueba
    let img = RgbImage::from_pixel(400, 300, Rgb([255, 100, 50]));
    img.save(&input_path).expect("Failed to write input test image");

    // Ejecutar pipeline en modo BW8 (rápido para pruebas)
    let (preproc, samples) = process_sstv_pipeline(
        &input_path,
        Some(&out_img_path),
        Some(&out_wav_path),
        Mode::Bw8,
        11025,
    )
    .expect("Pipeline failed");

    assert_eq!(preproc.width(), 160);
    assert_eq!(preproc.height(), 120);
    assert!(!samples.is_empty());
    assert!(out_img_path.exists());
    assert!(out_wav_path.exists());

    // Leer el archivo WAV generado y verificar estructura hound
    let reader = hound::WavReader::open(&out_wav_path).expect("Hound failed to read generated WAV");
    let spec = reader.spec();
    assert_eq!(spec.channels, 1);
    assert_eq!(spec.sample_rate, 11025);
    assert_eq!(spec.bits_per_sample, 16);
    assert_eq!(spec.sample_format, hound::SampleFormat::Int);
    assert_eq!(reader.duration() as usize, samples.len());

    // Limpieza
    let _ = std::fs::remove_file(input_path);
    let _ = std::fs::remove_file(out_img_path);
    let _ = std::fs::remove_file(out_wav_path);
}

#[test]
fn test_c_abi_functions() {
    unsafe {
        let mut width: u32 = 0;
        let mut height: u32 = 0;

        let m1 = CString::new("martin1").unwrap();
        let ret = sstv_encoder::sstv_get_mode_resolution(m1.as_ptr(), &mut width, &mut height);
        assert_eq!(ret, 0);
        assert_eq!(width, 320);
        assert_eq!(height, 256);

        let tx_time = sstv_encoder::sstv_get_mode_transmission_time(m1.as_ptr());
        assert!((tx_time - 114.297).abs() < 0.1);

        let invalid = CString::new("non_existent").unwrap();
        let ret_bad = sstv_encoder::sstv_get_mode_resolution(invalid.as_ptr(), &mut width, &mut height);
        assert_eq!(ret_bad, -3);
    }
}
