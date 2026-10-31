# sstv-encoder-rs 📻📺🦀

Read this in: [English](README.md) | [Español](README_es.md)

[![Crates.io](https://img.shields.io/crates/v/sstv-encoder.svg)](https://crates.io/crates/sstv-encoder)
[![Docs.rs](https://docs.rs/sstv-encoder/badge.svg)](https://docs.rs/sstv-encoder)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![CI](https://github.com/tcasaniv/sstv-encoder-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/tcasaniv/sstv-encoder-rs/actions/workflows/ci.yml)

Ultra high-performance **SSTV** (*Slow Scan Television*) encoder, automated image preprocessor, and analog FM audio synthesizer implemented in **Rust**.

Designed to generate SSTV transmissions with **100% standard compliance** with popular decoders like QSSTV, MMSSTV, Robot, Martin, Scottie, PD, and satellite/amateur radio receiving stations (ISS SSTV, HF/VHF bands).

---

## 🚀 Key Features

- ⚡ **Ultra Fast & Efficient**: Continuous-phase floating-point FM synthesis using precomputed sine lookup tables for zero phase-click distortion. Encodes long transmissions in milliseconds.
- 🖼️ **Automated Image Preprocessing**: High-quality **Lanczos3** resampling tailored to the exact aspect ratio and resolution demanded by each SSTV mode, with automatic color space conversion (RGB, YUV/YCrCb, and Grayscale).
- 💾 **Dual Output**: Synthesizes both the **preprocessed SSTV image** (PNG/JPG/BMP) and the modulated **16-bit PCM WAV audio**.
- 🎯 **Multi-Target Support**:
  - 🖥️ **Standalone Native CLI (`sstv-cli`)**: Out-of-the-box command line tool.
  - 📦 **Native Rust Crate (`sstv_encoder`)**: Pure Rust library ready to integrate into your crates.
  - 🌐 **WebAssembly (`wasm32-unknown-unknown`)**: Browser and Node.js compatible module via `wasm-bindgen`.
  - 🔌 **Dynamic C-ABI Library (`cdylib` / `.dll` / `.so` / `.dylib`)**: FFI interface for Python (`ctypes`/`cffi`), C, C++, C#, and Go.

---

## 📡 Supported SSTV Modes

| Mode | Alias | VIS Code | Resolution | TX Duration | Color Space | Notes & Usage |
| :--- | :---: | :---: | :---: | :---: | :---: | :--- |
| **Martin 1** | `M1` | `0xAC` (172) | 320 × 256 | 114.30 s | RGB (GBR) | Popular European standard, high fidelity |
| **Martin 2** | `M2` | `0x28` (40) | 320 × 256 | 58.06 s | RGB (GBR) | High-speed version of Martin 1 |
| **Scottie 1** | `S1` | `0x3C` (60) | 320 × 256 | 109.63 s | RGB (GBSR) | Widely used standard in the Americas |
| **Scottie 2** | `S2` | `0xB8` (184) | 320 × 256 | 71.09 s | RGB (GBSR) | Fast variant of Scottie 1 |
| **Scottie DX** | `SDX` | `0xCC` (204) | 320 × 256 | 268.89 s | RGB (GBSR) | Maximum noise immunity for weak HF signals |
| **Robot 36** | `R36` | `0x88` (136) | 320 × 240 | 36.00 s | YUV (Interleaved) | Standard mode used by the International Space Station (ISS) |
| **Robot 72** | `R72` | `0x0C` (12) | 320 × 240 | 72.00 s | YUV | Full color with luminance and chrominance |
| **PD 120** | `PD120` | `0x5F` (95) | 640 × 496 | 126.11 s | YUV (Interleaved) | High resolution, frequently transmitted from ISS |
| **PD 180** | `PD180` | `0x60` (96) | 640 × 496 | 187.06 s | YUV (Interleaved) | Extended line scan time for higher SNR |
| **PD 290** | `PD290` | `0xDE` (222) | 800 × 616 | 288.70 s | YUV (Interleaved) | Very high resolution mode |
| **B/W 8** | `BW8` | `0x82` (130) | 160 × 120 | 8.03 s | Grayscale | Ultra-fast black & white |
| **B/W 12** | `BW12` | `0x86` (134) | 160 × 120 | 12.00 s | Grayscale | Fast black & white |

---

## ⚙️ DSP Specifications

- **Standard frequencies:**
  - Sync pulse: **1200 Hz**
  - Black level / blanking: **1500 Hz**
  - White level: **2300 Hz**
  - Pixel luminance mapping: $f = 1500 + \left(\frac{\text{pixel}}{255} \times 800\right)\text{ Hz}$
  - VIS Bit 1: **1100 Hz**
  - VIS Bit 0: **1300 Hz**
  - VIS Leader tone: **1900 Hz**
- **Output audio format:** Lossless mono 16-bit signed PCM WAV (`i16`), configurable sample rate (default: 48000 Hz, compatible with 44100 Hz, 11025 Hz, etc.).

---

## 🛠️ Installation & Building

### Prerequisites
- [Rust & Cargo](https://rustup.rs/) (version 1.70 or later)

### 1. Build CLI and Dynamic C Library
```bash
cargo build --release
```
Artifacts located in `target/release/`:
- **CLI:** `sstv-cli` (or `sstv-cli.exe` on Windows)
- **Shared C Library:** `sstv_encoder.dll` (Windows), `libsstv_encoder.so` (Linux), or `libsstv_encoder.dylib` (macOS)

### 2. Build for WebAssembly (WASM)
```bash
rustup target add wasm32-unknown-unknown
cargo build --lib --target wasm32-unknown-unknown --features wasm --release
```

---

## 🖥️ Command-Line Interface (CLI)

### List all supported SSTV modes
```bash
sstv-cli --list-modes
```

### Encode image to WAV (Default mode: Martin 1)
```bash
sstv-cli input.jpg -o sstv_audio.wav
```

### Encode in Robot 36 mode, saving both preprocessed image and audio
```bash
sstv-cli photo.png -m robot36 --output-image sstv_scaled.png -o sstv_robot36.wav
```

### Encode in PD 120 mode (ISS standard) with 44.1 kHz sample rate
```bash
sstv-cli landscape.jpg -m pd120 --output-image pd120_scaled.png -o pd120.wav -s 44100
```

### Show help
```bash
sstv-cli --help
```

---

## 🦀 Using as a Rust Crate

Add to your `Cargo.toml`:
```toml
[dependencies]
sstv-encoder = "0.1"
```

### Example 1: Full pipeline (load file, preprocess, save image & WAV)
```rust
use sstv_encoder::{process_sstv_pipeline, Mode};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (preproc_image, samples) = process_sstv_pipeline(
        "input.jpg",
        Some("preprocessed_sstv.png"),
        Some("sstv_audio.wav"),
        Mode::Martin1,
        48000,
    )?;

    println!("Preprocessed resolution: {}x{}", preproc_image.width(), preproc_image.height());
    println!("Synthesized audio samples: {}", samples.len());
    Ok(())
}
```

### Example 2: In-memory preprocessing and encoding
```rust
use sstv_encoder::{encode_sstv, preprocess_image, save_wav, Mode};
use image::ImageReader;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let img = ImageReader::open("photo.png")?.decode()?;
    
    // 1. Resample to target mode geometry and color profile
    let preprocessed = preprocess_image(&img, Mode::Robot36);
    
    // 2. Synthesize continuous-phase PCM samples
    let samples = encode_sstv(&preprocessed, Mode::Robot36, 48000)?;
    
    // 3. Write 16-bit PCM WAV
    save_wav("robot36.wav", &samples, 48000)?;
    Ok(())
}
```

---

## 🔌 C / C++ / Python Integration (FFI)

Exported C-ABI functions:
```c
int sstv_process_files(
    const char* input_path,
    const char* out_image_path,
    const char* out_wav_path,
    const char* mode_str,
    uint32_t sample_rate
);

int sstv_get_mode_resolution(
    const char* mode_str,
    uint32_t* out_width,
    uint32_t* out_height
);

double sstv_get_mode_transmission_time(const char* mode_str);

int sstv_encode_rgb_buffer(
    uint32_t width,
    uint32_t height,
    const uint8_t* rgb_data,
    const char* mode_str,
    uint32_t sample_rate,
    int16_t** out_samples,
    size_t* out_samples_len
);

void sstv_free_samples(int16_t* ptr, size_t len);
```

Python call with `ctypes`:
```python
import ctypes

lib = ctypes.CDLL("./target/release/libsstv_encoder.so") # or sstv_encoder.dll on Windows

lib.sstv_process_files.argtypes = [
    ctypes.c_char_p,
    ctypes.c_char_p,
    ctypes.c_char_p,
    ctypes.c_char_p,
    ctypes.c_uint32,
]
lib.sstv_process_files.restype = ctypes.c_int

ret = lib.sstv_process_files(
    b"input.jpg",
    b"preprocessed.png",
    b"audio.wav",
    b"martin1",
    48000
)
assert ret == 0, f"Error: {ret}"
print("SSTV encoding completed from Python!")
```

---

## 🌐 WebAssembly Usage (JavaScript / TypeScript)

When compiled with `--features wasm`:

```javascript
import init, { process_sstv_wasm, get_available_modes_wasm } from './sstv_encoder.js';

await init();

// Query available modes
console.log(get_available_modes_wasm());

// Load image into Uint8Array
const response = await fetch('image.jpg');
const bytes = new Uint8Array(await response.arrayBuffer());

// Synthesize in WebAssembly
const result = process_sstv_wasm(bytes, "robot36", 48000);

console.log(`Resolution: ${result.width}x${result.height}`);
console.log(`Audio sample count: ${result.samples_len}`);

// Access preprocessed PNG bytes
const pngBytes = result.image_png;

// Access Int16Array PCM samples for Web Audio API
const audioSamples = result.audio_samples;
```

---

## 🧪 Running Tests

```bash
cargo test
```

---

## 👤 Author

**Terry Joel Casani Valencia**
- GitHub: [@tcasaniv](https://github.com/tcasaniv)

---

## 📄 License

This project is licensed under the **GNU General Public License v3.0 or later** ([GPL-3.0-or-later](LICENSE)).
