# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-10-30

### Added
- High-performance SSTV (Slow Scan Television) encoder and analog FM audio synthesizer in Rust.
- Continuous phase FM modulator with precalculated lookup tables for zero-distortion synthesis.
- Automatic image preprocessing with Lanczos3 resampling and color space conversion (RGB, YUV/YCrCb, Grayscale).
- Support for popular amateur radio SSTV modes:
  - Martin 1, Martin 2
  - Scottie 1, Scottie 2, Scottie DX
  - Robot 36, Robot 72 (Color)
  - Robot 8, Robot 24 (B&W)
  - PD 50, PD 90, PD 120, PD 160, PD 180, PD 240, PD 290
  - Wraase SC2 180
- Multi-target compilation support:
  - Standalone command-line interface (`sstv-cli`).
  - Native Rust crate (`sstv_encoder`).
  - WebAssembly module (`wasm32-unknown-unknown` with `wasm-bindgen`).
  - C-compatible dynamic library (`cdylib` / `.dll` / `.so` / `.dylib`).
- Double output generation (preprocessed image file and 16-bit PCM WAV audio).
- Comprehensive test suite covering audio synthesis, VIS headers, and image scaling.
