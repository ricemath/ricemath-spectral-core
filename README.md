# ricemath-spectral-core

Discrete Fourier, cosine and sine transforms for f32 and f64 with numpy conventions: any length, any choice of axes, a different transform on each axis, batches of unequal length and exact output uncertainties. no_std, no allocation, bit-identical on every platform through libm.

## Status

Started. Nothing is published. `PLAN.md` lists the functions that follow.

## Example

```rust
use ricemath_spectral_core::{Complex, Direction, Norm, dft_direct};
let x = [Complex::new(1.0, 0.0), Complex::new(2.0, 0.0)];
let mut out = [Complex::ZERO; 2];
dft_direct(&x, Direction::Forward, Norm::Backward, &mut out).unwrap();
assert_eq!(out[0].re, 3.0);
```

## Functions

- `real_transform`, `inverse_real_transform`, `real_transform_u`, `real_scratch_len`, type `RealKind`

- `fft`, `fft_u`, `rfft`, `rfft_u`, `irfft`, `irfft_u`, `fft_scratch_len`, `next_fast_len`
- `fftn`, `fftn_u`, `fftn_scratch_len`, `fftfreq`, `rfftfreq`, `fftshift`, `ifftshift`
- `AxisKind`, `transform_axes`, `transform_axes_u`, `transform_axes_scratch_len`, `fft_batch`, `fft_batch_u`, `fft_batch_scratch_len`
- `dft_direct`, `dft_direct_u`, `polar`, types `Complex`, `ComplexVariance`, `Direction` and `Norm`

## C library

`capi/` is the C library: a static and a shared library, a generated header and `docs/c-api.md`.

## WebAssembly package

`wasm/` is the package `@ricemath/spectral-core` for JavaScript and TypeScript. See `wasm/js/README.md`.

## Python package

`python/` is the package `pyrmathspectralcore` over the C library (ctypes, no dependency). See `python/README.md`.

## Limits

`rustfft`, `realfft` and `rustdct` already serve plain fast FFT in Rust, and this library does not try to be faster. It is for the DCT and DST of types I to IV, real transforms, N-d and mixed axes, batches of unequal length, numpy conventions, the same bits everywhere, and uncertainties. No threads, no dependency on `ndarray`: data is a slice with a shape. No backend for `scipy.fft` in 0.1.

## Licence

MIT OR Apache-2.0. See `PROVENANCE.md` for the sources.
