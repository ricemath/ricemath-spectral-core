# ricemath-spectral-core for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-core/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-core/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-core/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-core/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-core/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-core/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-core/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-core/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-core/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-core/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-core/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-core/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-core/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-spectral-core/blob/main/blood/README.md)

The Go package `spectralcore` finds the frequencies that are hidden in a list of numbers, and it tells you how sure you can be of each result. It uses the Go standard library only. It works with `float32` and `float64`.

## Install

The package is not released yet. Use it from a clone of the repository.

- Module path: `ricemath.com/spectral-core`
- Package name: `spectralcore`
- Go version: 1.24 or newer

Add these lines to the `go.mod` file of your program. Change the path in the `replace` line to the `go/` folder of your clone.

```text
require ricemath.com/spectral-core v0.1.0
replace ricemath.com/spectral-core => ../ricemath-spectral-core/go
```

## Quick start

The full page with a program, its output and every function is [docs/go.md](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/go.md).

## Functions

The functions accept float32 and float64.

`DftDirect`, `DftDirectU`, `Fft`, `FftU`, `Rfft`, `RfftU`, `Irfft`,
`IrfftU`, `RealTransform`, `RealTransformU`, `InverseRealTransform`,
`Fftn`, `FftnU`, `Rfftn`, `RfftnU`, `Irfftn`, `IrfftnU`,
`TransformAxes`, `TransformAxesU`, `FftBatch`, `FftBatchU`,
`Hartley`, `HartleyU`, `InverseHartley`, `Mdct`, `Imdct`,
`WalshHadamard`, `InverseWalshHadamard`, `Fftfreq`, `Rfftfreq`,
`Fftshift`, `Ifftshift`, `NextFastLen` and `NewPolar`.
Scratch queries are `FftScratchLen`, `RealScratchLen`, `FftnScratchLen`,
`RfftnScratchLen`, `IrfftnScratchLen`, `TransformAxesScratchLen` and
`FftBatchScratchLen`. `NewComplex` constructs a complex value.

Errors support `errors.Is`: `ErrInvalidInput`, `ErrLength` and
`ErrOverflow` match the three core variants. `ErrWrite` is a legacy
sentinel with no core producer. Inspect `InvalidInputError.Name`,
`LengthError.Name` or `OverflowError.Function` for the error detail.
The cgo boundary reports C code 4 as a null-pointer error and code 5
as an internal error. Safe slice wrappers cannot construct a
positive-length null pointer. See the full error map in docs/go.md.


Each function of the C library is in the package. The page with every function in plain words is [docs/pages/functions.md](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/functions.md).

## Release notes

- 0.1.0: first version. It has every function of the C library. See [CHANGELOG.md](https://github.com/ricemath/ricemath-spectral-core/blob/main/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
