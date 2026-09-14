//! SSTV Command-Line Encoder (sstv-cli)
//!
//! Generates SSTV audio signals (WAV) and preprocessed images from arbitrary input images.

use clap::Parser;
use sstv_encoder::{process_sstv_pipeline, Mode, DEFAULT_SAMPLE_RATE};
use std::path::PathBuf;
use std::time::Instant;

#[derive(Parser, Debug)]
#[command(name = "sstv-cli")]
#[command(author = "SSTV Contributors")]
#[command(version = "0.1.0")]
#[command(about = "High-performance SSTV (Slow Scan Television) encoder and image processor in Rust")]
struct Args {
    /// Input image file (PNG, JPEG, BMP, WebP)
    #[arg(value_name = "INPUT")]
    input: Option<PathBuf>,

    /// Output WAV audio file path
    #[arg(short = 'o', long = "output-wav", aliases = ["wav", "output"], value_name = "OUTPUT_WAV")]
    output_wav: Option<PathBuf>,

    /// Output preprocessed SSTV image path (PNG, JPG, BMP)
    #[arg(long = "output-image", aliases = ["img", "out-img"], value_name = "OUTPUT_IMAGE")]
    output_image: Option<PathBuf>,

    /// SSTV mode (e.g., martin1, martin2, scottie1, scottie2, scottiedx, robot36, robot72, pd120, pd180, pd290, bw8, bw12)
    #[arg(short = 'm', long = "mode", default_value = "martin1")]
    mode: String,

    /// Audio sample rate in Hz (default: 48000)
    #[arg(short = 's', long = "sample-rate", default_value_t = DEFAULT_SAMPLE_RATE)]
    sample_rate: u32,

    /// List all supported SSTV modes with details and exit
    #[arg(short = 'l', long = "list-modes")]
    list_modes: bool,
}

fn print_modes_table() {
    println!("\n╔══════════════════════════════════════════════════════════════════════════╗");
    println!("║                        SUPPORTED SSTV MODES                              ║");
    println!("╠════════════════╤════════╤═════════╤════════════╤══════════════╤══════════════╣");
    println!("║ Mode           │ Alias  │ VIS     │ Resolution │ Time (s)     │ Color Space  ║");
    println!("╠════════════════╪════════╪═════════╪════════════╪══════════════╪══════════════╣");

    for &mode in Mode::all() {
        let impl_ = mode.get_impl();
        let (w, h) = impl_.resolution();
        let color = match impl_.color_space() {
            sstv_encoder::ColorSpace::Rgb => "RGB",
            sstv_encoder::ColorSpace::Yuv => "YUV",
            sstv_encoder::ColorSpace::Grayscale => "Grayscale",
        };

        println!(
            "║ {:<14} │ {:<6} │ 0x{:02X}    │ {:>4}x{:<4}  │ {:>7.2} s   │ {:<12} ║",
            impl_.name(),
            impl_.short_name(),
            impl_.vis_code(),
            w,
            h,
            impl_.image_time(),
            color
        );
    }
    println!("╚════════════════╧════════╧═════════╧════════════╧══════════════╧══════════════╝\n");
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    if args.list_modes {
        print_modes_table();
        return Ok(());
    }

    let input_path = match args.input {
        Some(p) => p,
        None => {
            eprintln!("Error: Se requiere una imagen de entrada.");
            eprintln!("Uso: sstv-cli <INPUT> -o <OUTPUT_WAV> [--output-image <OUTPUT_IMG>] [-m <MODE>]");
            eprintln!("Ejecute 'sstv-cli --list-modes' para ver los modos disponibles o 'sstv-cli --help'.");
            std::process::exit(1);
        }
    };

    let mode = Mode::from_str(&args.mode).ok_or_else(|| {
        format!(
            "Modo SSTV desconocido '{}'. Use --list-modes para ver modos soportados.",
            args.mode
        )
    })?;

    let mode_impl = mode.get_impl();
    let (target_w, target_h) = mode_impl.resolution();

    println!("\n📻 ══════════════════════════════════════════════════════ 📻");
    println!("          SSTV ENCODER (Slow Scan Television)");
    println!("   High-Performance Audio Modulator & Image Preprocessor");
    println!("📻 ══════════════════════════════════════════════════════ 📻\n");

    println!("  [+] Modo:             {} ({})", mode_impl.name(), mode_impl.short_name());
    println!("  [+] Código VIS:       0x{:02X} (dec: {})", mode_impl.vis_code(), mode_impl.vis_code());
    println!("  [+] Resolución modo:  {}x{} px", target_w, target_h);
    println!("  [+] Tiempo TX aprox:  {:.2} segundos", mode_impl.image_time());
    println!("  [+] Tasa de audio:    {} Hz (16-bit Mono PCM)", args.sample_rate);
    println!("  [+] Archivo entrada:  {}", input_path.display());

    // Auto-generar nombres de salida por defecto si no se especificaron
    let output_wav = args.output_wav.or_else(|| {
        let stem = input_path.file_stem().and_then(|s| s.to_str()).unwrap_or("sstv");
        Some(PathBuf::from(format!("{}_{}.wav", stem, mode_impl.short_name().to_lowercase())))
    });

    if let Some(ref wav) = output_wav {
        println!("  [+] Salida audio WAV: {}", wav.display());
    }
    if let Some(ref img) = args.output_image {
        println!("  [+] Salida imagen:    {}", img.display());
    }

    println!("\n  🔄 Iniciando pipeline SSTV (preprocesamiento, modulación y codificación)...");
    let start_time = Instant::now();

    let (preproc_img, samples) = process_sstv_pipeline(
        &input_path,
        args.output_image.as_ref(),
        output_wav.as_ref(),
        mode,
        args.sample_rate,
    )?;

    let elapsed = start_time.elapsed();
    let audio_duration = samples.len() as f64 / args.sample_rate as f64;

    println!("  ✨ ¡Procesamiento completado con éxito!");
    println!("  --------------------------------------------------");
    println!("  [✓] Imagen SSTV:      {}x{} px", preproc_img.width(), preproc_img.height());
    println!("  [✓] Muestras audio:   {} muestras PCM", samples.len());
    println!("  [✓] Duración audio:   {:.2} s", audio_duration);
    println!("  [✓] Tiempo de cómputo:{:.2?}", elapsed);
    println!("  --------------------------------------------------\n");

    Ok(())
}
