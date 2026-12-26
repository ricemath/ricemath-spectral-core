# ricemathspectralcore for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-core/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-core/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-core/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-core/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-core/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-core/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-spectral-core/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-core/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-core/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/under-construction.md#vb)

Fourier, cosine and sine transforms for R, with exact output uncertainties. It follows the numpy conventions. It calls the C library of `ricemath-spectral-core`. Licence: MIT OR Apache-2.0. This package is not published yet.

## What the library does

It finds the frequencies that are hidden in a list of numbers. The list can have any length. It can also tell you how sure you can be of each result: give the uncertainty of each sample and you get the uncertainty of each result.

## Install

1. Build the C library: `cargo build --release --manifest-path capi/Cargo.toml`.
2. Install the package: `R CMD INSTALL r`.

The build reads the library from `target/release`. To use another folder, set `RICEMATH_CAPI_LIB` to it before you install.

## Example

```r
library(ricemathspectralcore)
x <- c(1, 2, 3, 4)
bins <- rfft(x)
bins
#> [1] 10+0i -2+2i -2+0i
irfft(bins)
#> [1] 1 2 3 4
```

Four real samples go in, and three bins come out. `irfft` gives the samples back.

Note: `fft` has the same name as `stats::fft`. After `library(ricemathspectralcore)`, R uses this package's `fft`. Write `ricemathspectralcore::fft` to be sure.

## How to read an error

A function that rejects its input stops with an R error of class `spectral_error`. The message names the argument and the rule.

```r
fft(c(1, 2), norm = "x")
#> Error: norm: must be one of backward, ortho, forward
```

The condition has three fields: `kind` (`invalid-input`, `length`, `overflow`, `null-pointer` or `internal`), `name` (the argument) and `reason`. A size that does not fit also has the class `spectral_overflow_error`. Catch it with `tryCatch(..., spectral_error = function(e) e$reason)`. R does not stop.

## Uncertainty

Give `std_dev` to any transform. It is one standard uncertainty for each sample, or one number for all samples, in the unit of the samples. The functions then return a list. For a complex result the list has `value` and `variance`. `variance` is a matrix with one row for each output and the columns `re`, `im` and `covariance`: the variance of the real part, the variance of the imaginary part and their covariance. For a real result the list has `value` and `std_dev`. The errors of two samples are independent.

For complex samples, the real and imaginary parts of `std_dev` give the standard uncertainties of the two parts. A real `std_dev` gives zero uncertainty for the imaginary part. Use `1 + 1i` to give unit uncertainty to both parts.

## Arrays with several axes

`x` is a flat vector in C order: the last axis changes fastest. `shape` gives the length of each axis. `axes` count from 0.

## Functions

All functions work in double precision. A complex number is an R `complex`. A norm is `"backward"`, `"ortho"` or `"forward"`. A direction is `"forward"` or `"inverse"`.

### fft

Turns complex samples into bins, one for each frequency. The length can be any whole number.

**Inputs:** `x`, samples in any unit; `direction`; `norm`; optional `std_dev` in the unit of `x`.
**Result:** A complex vector of the same length and unit. With `std_dev`: a list with `value` and `variance` (unit squared).

### dft_direct

The same result as `fft`, by the direct sum. It is slow. Use it as a reference.

**Inputs and result:** As `fft`.

### rfft

The Fourier transform of real samples. It gives `length(x) %/% 2 + 1` bins.

**Inputs:** `x`, real samples; `norm`; optional `std_dev`.
**Result:** A complex vector, in the unit of `x`. With `std_dev`: a list with `value` and `variance`.

### irfft

Goes back from the bins of `rfft` to real samples.

**Inputs:** `x`, bins; `norm`; `n`, the number of samples (default `2 * (length(x) - 1)`); optional complex `std_dev`.
**Result:** A real vector of length `n`, in the unit of `x`. With `std_dev`: a list with `value` and `std_dev`.

### real_transform

A cosine or sine transform of type I to VIII. `kind` is `"dct1"` to `"dct8"` or `"dst1"` to `"dst8"`.

**Inputs:** `x`, real samples; `kind`; `norm`; optional `std_dev`.
**Result:** A real vector of the same length and unit. With `std_dev`: a list with `value` and `std_dev`.

### inverse_real_transform

Undoes `real_transform` for the same `kind` and `norm`.

**Inputs:** `x`, `kind`, `norm`. **Result:** A real vector.

### fftn

The Fourier transform along the axes that you choose, for an array with several axes.

**Inputs:** `x`, `shape`, `axes`, `direction`, `norm`, optional `std_dev`.
**Result:** A complex vector. With `std_dev`: a list with `value` and `variance`.

### transform_axes

A different transform on each axis. `kinds` has one name for each axis: `"none"`, `"fft"`, `"ifft"`, `"dct1"` to `"dct8"` or `"dst1"` to `"dst8"`.

**Inputs:** `x`, `shape`, `kinds`, `norm`, optional `std_dev`.
**Result:** A complex vector. With `std_dev`: a list with `value` and `variance`.

### fft_batch

The Fourier transform of rows of unequal length. Row `i` holds the samples from `offsets[i]` up to, but not including, `offsets[i + 1]`, counted from 0.

**Inputs:** `x`, `offsets`, `direction`, `norm`, optional `std_dev`.
**Result:** A complex vector with the rows one after the other. With `std_dev`: a list with `value` and `variance`.

### rfftn

The Fourier transform of a real array along the axes that you choose. The last axis in `axes` keeps `n %/% 2 + 1` bins.

**Inputs:** `x`, real samples (`prod(shape)` of them, last axis fastest); `shape`; `axes`, counted from 0; `norm`; optional `std_dev` in the unit of `x`.
**Result:** A complex vector of the half spectrum. With `std_dev`: a list with `value` and `variance`.
**Errors:** A `spectral_error` for an empty shape, an axis outside the shape, an axis that occurs two times, or a wrong length.
**Example:** `rfftn(c(1, 2, 3, 4), c(2, 2), c(0, 1))` gives the real parts `10, -2, -4, 0`.

### irfftn

Goes back from the half spectrum of `rfftn` to real samples. `shape` is the shape of the real result.

**Inputs:** `x`, complex bins; `shape`; `axes`; `norm`; optional complex `std_dev`.
**Result:** A real vector of `prod(shape)` values. With `std_dev`: a list with `value` and `std_dev`.
**Example:** `irfftn(rfftn(c(1, 2, 3, 4), c(2, 2), c(0, 1)), c(2, 2), c(0, 1))` gives `1, 2, 3, 4`.

### hartley and inverse_hartley

The Hartley transform of real samples: each output is the sum of `x[j] * (cos(2 pi j k / n) + sin(2 pi j k / n))`. `inverse_hartley` undoes it for the same `norm`.

**Inputs:** `x`, real samples; `norm`; optional `std_dev` (`hartley` only).
**Result:** A real vector of the same length. With `std_dev`: a list with `value` and `std_dev`.
**Errors:** A `spectral_error` for an empty or not finite `x`.
**Example:** `hartley(c(1, 0, 0, 0))` gives `1, 1, 1, 1`.

### mdct and imdct

`mdct(x, window)` turns a block of `2N` samples into `N` values. `imdct(x, window)` turns `N` values into `2N` windowed samples. Blocks that overlap by `N` add to the signal when the window obeys `w[n]^2 + w[n + N]^2 = 1`.

**Inputs:** `x`; `window`, real, of `2N` values.
**Result:** A real vector.
**Errors:** A `spectral_error` for an odd or empty `x`, or a `window` of the wrong length.
**Example:** `length(mdct(c(1, 2, 3, 4), c(1, 1, 1, 1)))` is `2`.

### walsh_hadamard and inverse_walsh_hadamard

The Walsh-Hadamard transform of real samples. The count is a power of 2. `order` is `"natural"` or `"sequency"`. The inverse takes the same `order` and `norm`.

**Inputs:** `x`; `order`; `norm`.
**Result:** A real vector of the same length.
**Errors:** A `spectral_error` for a count that is not a power of 2, or an `order` that is not a name above.
**Example:** `walsh_hadamard(c(1, 1, 1, 1))` gives `4, 0, 0, 0`.

### Cells and scratch lengths

R makes the scratch memory of each call itself, so `rfftn_scratch_len` and `irfftn_scratch_len` are not in the R package. The functions that use a scratch call the C library with a scratch of the right size.

### fftfreq and rfftfreq

`fftfreq(n, spacing = 1)` gives the frequency of each of the `n` bins of `fft`. `rfftfreq(n, spacing = 1)` gives the `n %/% 2 + 1` frequencies of `rfft`. The unit is 1 / (unit of `spacing`).

### fftshift and ifftshift

`fftshift(x, shape, axes)` moves the zero frequency to the centre along `axes`. `ifftshift` undoes it. Both return a new complex vector.

### next_fast_len

`next_fast_len(n)` gives the least length that is at least `n` and has only the factors 2, 3 and 5. These lengths are the fastest.

### polar

Turns one complex result and its variance into an amplitude and a phase, each with an uncertainty.

**Inputs:** `value`, one complex number; `variance`, `c(var_re, var_im, covariance)` in the unit of `value` squared.
**Result:** A named numeric vector: `amplitude`, `amplitude_std_dev`, `phase` in radians from -pi to pi, and `phase_std_dev` in radians. For `3 + 4i` with no variance the amplitude is 5.
**Error:** A value that is zero within its uncertainty has no phase. The function raises a `spectral_error`.

## Release notes

- 0.1.0: first version. All functions of the C library, in double precision, with the `std_dev` form of each.

## Source

https://github.com/ricemath/ricemath-spectral-core/tree/main/r

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
