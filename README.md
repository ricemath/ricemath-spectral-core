# ricemath-spectral-core

This library finds the frequencies that are hidden in a list of numbers, for lists of any length, and it can also tell you how sure you can be of each result. It does this with Fourier, cosine and sine transforms for f32 and f64 with numpy conventions, no_std, no allocation, and the same bits on every platform through libm.

What you can do with it:

- Find the frequencies in a list of complex samples: `fft`. Use `rfft` for real samples and `irfft` to go back.
- Find the frequencies in an image or another array with several axes: `fftn`, or a different transform on each axis with `transform_axes`.
- Transform many rows of unequal length in one call: `fft_batch`.
- Compute a cosine or sine transform of types I to IV: `real_transform` and `inverse_real_transform`.
- Get an uncertainty for each result from the uncertainty of each sample: the `_u` forms, such as `fft_u`.
- Turn a result and its uncertainty into an amplitude and a phase: `polar`.
- Label and arrange a spectrum: `fftfreq`, `rfftfreq`, `fftshift` and `ifftshift`.

The page with every function, drawings and word explanations is [docs/pages/functions.md](docs/pages/functions.md).

## Status

Started. The crate is published as 0.1.0. `PLAN.md` lists the functions that follow.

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
- `fftn`, `fftn_u`, `fftn_scratch_len`, `rfftn`, `rfftn_u`, `irfftn`, `irfftn_u`, `rfftn_scratch_len`, `irfftn_scratch_len`, `fftfreq`, `rfftfreq`, `fftshift`, `ifftshift`
- `AxisKind`, `transform_axes`, `transform_axes_u`, `transform_axes_scratch_len`, `fft_batch`, `fft_batch_u`, `fft_batch_scratch_len`
- `dft_direct`, `dft_direct_u`, `polar`, types `Complex`, `ComplexVariance`, `Direction` and `Norm`

## C library

`capi/` is the C library: a static and a shared library, a generated header and `docs/c-api.md`.

## WebAssembly package

`wasm/` is the package `@ricemath/spectral-core` for JavaScript and TypeScript. See `wasm/js/README.md`.

A pure Go port of every function is in `go/` (package `spectralcore`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

A native Ada 2022 port of every function is in `ada/` (Alire crate `ricemath_spectral_core`, generic over the float type); see [docs/ada.md](docs/ada.md).

- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)
- Perl binding `Math::RiceMath::SpectralCore` in `perl/`: [docs/perl.md](docs/perl.md)
- MATLAB and Octave functions `ricemath.spectralcore.*` in `matlab/`: [docs/matlab.md](docs/matlab.md)

## Python package

`python/` is the package `pyrmathspectralcore` over the C library (ctypes, no dependency). See `python/README.md`.

`java/` is the package `com.ricemath.spectralcore` over the C library (Foreign Function and Memory API, no dependency). See `java/README.md`.

## Limits

`rustfft`, `realfft` and `rustdct` already serve plain fast FFT in Rust, and this library does not try to be faster. It is for the DCT and DST of types I to IV, real transforms, N-d and mixed axes, batches of unequal length, numpy conventions, the same bits everywhere, and uncertainties. No threads, no dependency on `ndarray`: data is a slice with a shape. No backend for `scipy.fft` in 0.1.

## Licence

MIT OR Apache-2.0. See `PROVENANCE.md` for the sources.

The [COBOL binding](cobol/README.md) calls the C library with GnuCOBOL 3 or later.
Its copybooks cover both float widths and the uncertainty functions.

<!-- bibliography:start -->
Sources: 22 of 42 public functions show a complete source and method; 20 stay in the gap list. See [the bibliography](docs/pages/bibliography.md).
<!-- bibliography:end -->
