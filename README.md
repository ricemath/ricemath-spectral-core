# ricemath-spectral-core

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-core/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-core/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-core/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-core/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-core/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-core/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-core/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-core/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-core/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-core/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-core/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-core/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-core/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-spectral-core/blob/main/blood/README.md)

This library finds the frequencies that are hidden in a list of numbers, for lists of any length, and it can also tell you how sure you can be of each result. It does this with Fourier, cosine and sine transforms for f32 and f64 with numpy conventions, no_std, no allocation, and the same bits on every platform through libm.

What you can do with it:

- Find the frequencies in a list of complex samples: `fft`. Use `rfft` for real samples and `irfft` to go back.
- Find the frequencies in an image or another array with several axes: `fftn`, or a different transform on each axis with `transform_axes`.
- Transform many rows of unequal length in one call: `fft_batch`.
- Compute a cosine or sine transform of types I to IV: `real_transform` and `inverse_real_transform`.
- Get an uncertainty for each result from the uncertainty of each sample: the `_u` forms, such as `fft_u`.
- Turn a result and its uncertainty into an amplitude and a phase: `polar`.
- Label and arrange a spectrum: `fftfreq`, `rfftfreq`, `fftshift` and `ifftshift`.

## Install

```text
cargo add ricemath-spectral-core
```

### Without the standard library

The default build has the feature `std`. This library has no feature that you must select. The feature `std` is on by default, and the library has no code that needs it today, so it gives no function. For a system without the standard library, such as a small chip, turn the default off in `Cargo.toml`:

```toml
[dependencies]
ricemath-spectral-core = { version = "0.1.0", default-features = false }
```

The library has no other features that you can select.

## Quick start

```rust
use ricemath_spectral_core::{Complex, Direction, Norm, dft_direct};

fn main() {
    let x = [Complex::new(1.0, 0.0), Complex::new(2.0, 0.0)];
    let mut out = [Complex::ZERO; 2];
    dft_direct(&x, Direction::Forward, Norm::Backward, &mut out).unwrap();
    for v in out {
        println!("{:.3} {:.3}", v.re, v.im);
    }
}
```

It prints:

```text
3.000 0.000
-1.000 -0.000
```

## Functions

The page with every function, drawings and word explanations is [docs/pages/functions.md](docs/pages/functions.md). For numbers that have an uncertainty, read the guide [docs/guide/numbers-with-an-uncertainty.md](docs/guide/numbers-with-an-uncertainty.md).

**Number types.** A function `name` takes `f64`; `name_f32` takes `f32` and rounds once; `name_u` takes measured numbers; `name_ratio` takes integers or exact ratios. For example, with backward normalization, `rfft` on `[1, 2, 3, 4]`, the `f32` form on `[1_f32, 2, 3, 4]`, `rfft_u` with zero standard deviations, and `rfft_ratio` on `[1_i64, 2, 3, 4]` each give `[10+0i, -2+2i, -2+0i]`. A ratio result is exact when the function has a supported formula made from exact arithmetic; its formula is listed in the number-form table. Otherwise, the input ratios round once to `f64` before the function runs. Fourier results use sine and cosine. A 64-bit integer that `f64` cannot hold is an error. The list is `docs/number-forms.tsv`.

 In short:

- `real_transform`, `inverse_real_transform`, `real_transform_u`, `real_scratch_len`, type `RealKind`
- `fft`, `fft_u`, `rfft`, `rfft_u`, `irfft`, `irfft_u`, `fft_scratch_len`, `next_fast_len`
- `fftn`, `fftn_u`, `fftn_scratch_len`, `rfftn`, `rfftn_u`, `irfftn`, `irfftn_u`, `rfftn_scratch_len`, `irfftn_scratch_len`, `fftfreq`, `rfftfreq`, `fftshift`, `ifftshift`
- `AxisKind`, `transform_axes`, `transform_axes_u`, `transform_axes_scratch_len`, `fft_batch`, `fft_batch_u`, `fft_batch_scratch_len`
- `hartley`, `inverse_hartley`, `hartley_u`, `mdct`, `mdct_u`, `imdct`, `imdct_u`, `walsh_hadamard`, `walsh_hadamard_u`, `inverse_walsh_hadamard`, `inverse_walsh_hadamard_u`, type `WalshOrder`
- `dft_direct`, `dft_direct_u`, `polar`, types `Complex`, `ComplexVariance`, `Direction` and `Norm`

## C library

`capi/` is the C library: a static and a shared library, a generated header and `docs/c-api.md`.

## WebAssembly package

`wasm/` is the package `@ricemath/spectral-core` for JavaScript and TypeScript. See `wasm/js/README.md`.

A pure Go port of every function is in `go/` (package `spectralcore`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

A native Ada 2022 port of every function is in `ada/` (Alire crate `ricemath_spectral_core`, generic over the float type); see [docs/ada.md](docs/ada.md).

- [Task guides and question index](docs/guide/index.md)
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

The [bibliography](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/bibliography/README.md) names the source of each function.

## Release notes

- 0.1.0: first version. It has the Fourier, cosine and sine transforms, the Hartley, MDCT and Walsh-Hadamard transforms, and the `_u` forms that give the uncertainty of each result.
- More changes are in [CHANGELOG.md](CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
