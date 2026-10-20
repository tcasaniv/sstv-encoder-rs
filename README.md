# sstv-encoder-rs 📻📺🦀

Codificador **SSTV** (*Slow Scan Television*), preprocesador de imágenes y modulador de audio analógico FM de ultra alto rendimiento implementado en **Rust**.

Diseñado para generar transmisiones de televisión de barrido lento (SSTV) con **100% de compatibilidad** con el estándar QSSTV, MMSSTV, Robot, Martin, Scottie, PD y decodificadores satelitales/radioaficionados (ISS SSTV, HF/VHF).

---

## 🚀 Características Principales

- ⚡ **Ultra Rápido y Eficiente**: Modulación FM por acumulador de fase continuo de punto flotante sin cortes de fase (*phase-continuous FM synthesis*). Codifica decenas de segundos de audio SSTV en milisegundos.
- 🖼️ **Preprocesamiento Automático de Imagen**: Reescalado de alta calidad (**Lanczos3**) adaptado a la relación de aspecto y resolución exacta requerida por cada modo SSTV, con soporte de conversión de color (RGB, YUV/YCrCb y escala de grises).
- 💾 **Doble Salida**: Genera tanto la **imagen SSTV preprocesada** (PNG/JPG/BMP) como el **audio WAV PCM de 16 bits** modulado.
- 🎯 **Multi-Objetivo**:
  - 🖥️ **CLI independiente nativo (`sstv-cli`)**: Herramienta de línea de comandos lista para usar.
  - 📦 **Crate Rust nativo (`sstv_encoder`)**: Librería para importar directamente en otros proyectos Rust.
  - 🌐 **WebAssembly (`wasm32-unknown-unknown`)**: Módulo compatible con navegadores y Node.js vía `wasm-bindgen`.
  - 🔌 **Librería dinámica C-ABI (`cdylib` / `.dll` / `.so` / `.dylib`)**: Para integración FFI con Python, C, C++, C#, Go, etc.

---

## 📡 Modos SSTV Soportados

| Modo | Alias | Código VIS | Resolución | Tiempo TX | Espacio de Color | Uso / Notas |
| :--- | :---: | :---: | :---: | :---: | :---: | :--- |
| **Martin 1** | `M1` | `0xAC` (172) | 320 × 256 | 114.30 s | RGB (GBR) | Modo europeo muy popular, excelente calidad |
| **Martin 2** | `M2` | `0x28` (40) | 320 × 256 | 58.06 s | RGB (GBR) | Versión rápida de Martin 1 |
| **Scottie 1** | `S1` | `0x3C` (60) | 320 × 256 | 109.63 s | RGB (GBSR) | Modo estándar muy utilizado en EE. UU. |
| **Scottie 2** | `S2` | `0xB8` (184) | 320 × 256 | 71.09 s | RGB (GBSR) | Versión más rápida de Scottie 1 |
| **Scottie DX** | `SDX` | `0xCC` (204) | 320 × 256 | 268.89 s | RGB (GBSR) | Máxima fidelidad y resistencia a ruido en HF |
| **Robot 36** | `R36` | `0x88` (136) | 320 × 240 | 36.00 s | YUV (Interleaved) | Modo estándar de la Estación Espacial Internacional (ISS) |
| **Robot 72** | `R72` | `0x0C` (12) | 320 × 240 | 72.00 s | YUV | Color completo con luminancia y crominancia |
| **PD 120** | `PD120` | `0x5F` (95) | 640 × 496 | 126.11 s | YUV (Interleaved) | Alta resolución, utilizado frecuentemente en la ISS |
| **PD 180** | `PD180` | `0x60` (96) | 640 × 496 | 187.06 s | YUV (Interleaved) | Mayor tiempo de línea para mejor relación S/N |
| **PD 290** | `PD290` | `0xDE` (222) | 800 × 616 | 288.70 s | YUV (Interleaved) | Muy alta resolución |
| **B/W 8** | `BW8` | `0x82` (130) | 160 × 120 | 8.03 s | Grayscale | Blanco y negro ultrarrápido |
| **B/W 12** | `BW12` | `0x86` (134) | 160 × 120 | 12.00 s | Grayscale | Blanco y negro rápido |

---

## ⚙️ Especificaciones DSP

- **Frecuencias estándar:**
  - Pulso de sincronismo: **1200 Hz**
  - Nivel negro (*black level / blanking*): **1500 Hz**
  - Nivel blanco (*white level*): **2300 Hz**
  - Rango de brillo de píxeles: $f = 1500 + \left(\frac{\text{pixel}}{255} \times 800\right)\text{ Hz}$
  - Bit 1 VIS: **1100 Hz**
  - Bit 0 VIS: **1300 Hz**
  - Tono de cabecera VIS: **1900 Hz**
- **Formato de audio de salida:** WAV mono PCM sin pérdidas de 16 bits (`i16`), tasa configurable (predeterminada: 48000 Hz, compatible con 44100 Hz, 11025 Hz, etc.).

---

## 🛠️ Instalación y Compilación

### Requisitos previos
- [Rust & Cargo](https://rustup.rs/) (1.70 o superior)

### 1. Compilar Ejecutable CLI y Librería Dinámica C
```bash
cargo build --release
```
Los artefactos generados en `target/release/`:
- **CLI:** `sstv-cli` (o `sstv-cli.exe` en Windows)
- **Librería Dinámica C:** `sstv_encoder.dll` (Windows), `libsstv_encoder.so` (Linux) o `libsstv_encoder.dylib` (macOS)

### 2. Compilar para WebAssembly (WASM)
```bash
rustup target add wasm32-unknown-unknown
cargo build --lib --target wasm32-unknown-unknown --features wasm --release
```

---

## 🖥️ Uso desde la Línea de Comandos (CLI)

### Listar todos los modos soportados
```bash
sstv-cli --list-modes
```

### Codificar imagen a WAV (Modo por defecto: Martin 1)
```bash
sstv-cli input.jpg -o sstv_audio.wav
```

### Codificar en modo Robot 36 guardando la imagen preprocesada y el audio
```bash
sstv-cli foto.png -m robot36 --output-image sstv_scaled.png -o sstv_robot36.wav
```

### Codificar en modo PD 120 (usado en la ISS) con tasa de muestreo de 44100 Hz
```bash
sstv-cli paisaje.jpg -m pd120 --output-image pd120_scaled.png -o pd120.wav -s 44100
```

### Ver ayuda de comandos
```bash
sstv-cli --help
```

---

## 🦀 Uso como Librería Nativa en Rust

Agrega la dependencia a tu `Cargo.toml`:
```toml
[dependencies]
sstv-encoder = { path = "../sstv-encoder-rs" }
```

### Ejemplo 1: Pipeline completo (cargar archivo, preprocesar, guardar imagen y WAV)
```rust
use sstv_encoder::{process_sstv_pipeline, Mode};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (preproc_image, samples) = process_sstv_pipeline(
        "entrada.jpg",
        Some("preprocesada_sstv.png"),
        Some("audio_sstv.wav"),
        Mode::Martin1,
        48000,
    )?;

    println!("Imagen preprocesada: {}x{}", preproc_image.width(), preproc_image.height());
    println!("Muestras de audio generadas: {}", samples.len());
    Ok(())
}
```

### Ejemplo 2: Preprocesar y codificar en memoria
```rust
use sstv_encoder::{encode_sstv, preprocess_image, save_wav, Mode};
use image::ImageReader;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let img = ImageReader::open("foto.png")?.decode()?;
    
    // 1. Preprocesar la imagen al tamaño y espacio de color del modo
    let preprocessed = preprocess_image(&img, Mode::Robot36);
    
    // 2. Codificar a muestras PCM i16
    let samples = encode_sstv(&preprocessed, Mode::Robot36, 48000)?;
    
    // 3. Guardar archivo WAV
    save_wav("robot36.wav", &samples, 48000)?;
    Ok(())
}
```

---

## 🔌 Integración FFI en C / C++ / Python (cdylib)

La librería exporta funciones C-ABI estándar con `#[no_mangle]`:

### Funciones C-ABI exportadas:
```c
// Procesa archivos de entrada/salida directamente
int sstv_process_files(
    const char* input_path,
    const char* out_image_path,
    const char* out_wav_path,
    const char* mode_str,
    uint32_t sample_rate
);

// Obtiene la resolución requerida por el modo
int sstv_get_mode_resolution(
    const char* mode_str,
    uint32_t* out_width,
    uint32_t* out_height
);

// Obtiene el tiempo estimado de transmisión en segundos
double sstv_get_mode_transmission_time(const char* mode_str);

// Codifica un búfer de memoria RGB en muestras i16
int sstv_encode_rgb_buffer(
    uint32_t width,
    uint32_t height,
    const uint8_t* rgb_data,
    const char* mode_str,
    uint32_t sample_rate,
    int16_t** out_samples,
    size_t* out_samples_len
);

// Libera la memoria de muestras
void sstv_free_samples(int16_t* ptr, size_t len);
```

### Ejemplo en Python usando `ctypes`:
```python
import ctypes

# Cargar la DLL compilada
lib = ctypes.CDLL("./target/release/sstv_encoder.dll") # O .so en Linux

# Definir prototipo
lib.sstv_process_files.argtypes = [
    ctypes.c_char_p,
    ctypes.c_char_p,
    ctypes.c_char_p,
    ctypes.c_char_p,
    ctypes.c_uint32,
]
lib.sstv_process_files.restype = ctypes.c_int

# Ejecutar pipeline
ret = lib.sstv_process_files(
    b"input.jpg",
    b"preprocessed.png",
    b"audio.wav",
    b"martin1",
    48000
)
assert ret == 0, f"Error: {ret}"
print("¡Codificación SSTV completada desde Python!")
```

---

## 🌐 Uso en WebAssembly (WASM)

Cuando se compila con `--features wasm`:

```javascript
import init, { process_sstv_wasm, get_available_modes_wasm } from './sstv_encoder.js';

await init();

// Ver modos disponibles
console.log(get_available_modes_wasm());

// Cargar imagen en Uint8Array
const response = await fetch('image.jpg');
const bytes = new Uint8Array(await response.arrayBuffer());

// Procesar en WebAssembly
const result = process_sstv_wasm(bytes, "robot36", 48000);

console.log(`Resolución: ${result.width}x${result.height}`);
console.log(`Muestras de audio: ${result.samples_len}`);

// Obtener la imagen PNG preprocesada
const pngBytes = result.image_png;

// Obtener muestras PCM Int16Array para Web Audio API
const audioSamples = result.audio_samples;
```

---

## 🧪 Pruebas Automatizadas

Para ejecutar todas las pruebas unitarias y de integración:
```bash
cargo test
```

---

## 🏷️ Versionado y Releases

El proyecto utiliza [SemVer](https://semver.org/) y etiquetas de Git (`v*`).
Los flujos de trabajo de GitHub Actions compilan automáticamente los binarios para Linux (`x86_64`), Windows (`x86_64`) y macOS (`x86_64`) junto con las librerías dinámicas correspondientes en cada release.

```bash
git tag -a v0.1.0 -m "Release v0.1.0: Initial release of sstv-encoder-rs"
git push origin v0.1.0
```

---

## 📄 Licencia

Este proyecto está bajo la licencia **GPL-3.0-or-later**. Consulta el archivo [LICENSE](LICENSE) para más detalles.
