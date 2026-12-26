# ricemath_spectral_core for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-core/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-core/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-core/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-core/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-core/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-core/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-spectral-core/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-core/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-core/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/under-construction.md#vb)

Fourier, cosine and sine transforms for Fortran, with exact output uncertainties. It follows the numpy conventions. It is an `iso_c_binding` module that calls the C library of `ricemath-spectral-core`. Fortran 2018. Licence: MIT OR Apache-2.0. This package is not published yet.

## Install

1. `cargo build --release --manifest-path capi/Cargo.toml`
2. In `fortran/`, run `fpm build --link-flag "../target/release/libricemath_spectral_core_capi.a -ldl -lpthread -lm"`.

You need `gfortran` and `fpm`. To run the tests, run `bash fortran/test.sh` from the repository root.

## Example

```fortran
program demo
  use ricemath_spectral_core
  implicit none
  complex(dp) :: x(4), y(4)
  integer :: stat
  x = [(1_dp, 0_dp), (2_dp, 0_dp), (3_dp, 0_dp), (4_dp, 0_dp)]
  call fft(x, y, stat)
  print *, y
end program demo
```

Output: the four values are `10`, `-2+2i`, `-2` and `-2-2i`.

`std_dev` is an optional argument: one standard uncertainty for each sample, in the unit of the samples. When you give it, you must also give `variance`, an array that receives the output covariance values (the same as the `_u` functions of the C header).

## Errors

Each subroutine has an `integer, intent(out) :: stat`. Zero (`RM_OK`) means success. Other values: `RM_INVALID_INPUT` (1), `RM_LENGTH` (2), `RM_OVERFLOW` (3), `RM_NULL_POINTER` (4), `RM_INTERNAL` (5). The optional `msg` argument receives the name of the argument and the reason. A bad input never stops the program: check `stat`.

## Functions

Choices are integer constants: `direction` is `RM_FORWARD` or `RM_INVERSE`; `norm` is `RM_NORM_BACKWARD`, `RM_NORM_ORTHO` or `RM_NORM_FORWARD`; `kind` is `RM_DCT1` to `RM_DCT8` or `RM_DST1` to `RM_DST8`; `order` is `RM_WALSH_NATURAL` or `RM_WALSH_SEQUENCY`. The caller gives the `out` array with the right size.

- `dft(x, out, stat, direction, norm, std_dev, variance, msg)`: the direct sum, any length.
- `fft(x, out, stat, direction, norm, std_dev, variance, msg)`: complex transform, any length.
- `rfft(x, out, stat, norm, std_dev, variance, msg)` and `irfft(x, out, stat, norm, std_dev, out_std_dev, msg)`: real transforms.
- `real_transform(x, out, kind, stat, norm, std_dev, out_std_dev, msg)` and `inverse_real_transform(x, out, kind, stat, norm, msg)`: DCT and DST of types I to VIII.
- `fftn(x, shape, axes, out, stat, direction, norm, std_dev, variance, msg)`: N-d array in C order, some axes.
- `rfftn(x, shape, axes, out, stat, norm, std_dev, variance, msg)`: real N-d transform. The last of `axes` keeps `n / 2 + 1` bins, so `out` holds the half spectrum. `variance` has shape `(3, size(out))`.
- `irfftn(x, shape, axes, out, stat, norm, std_dev, out_std_dev, msg)`: the inverse. `shape` is the shape of the real result `out`.
- `hartley(x, out, stat, norm, std_dev, out_std_dev, msg)` and `inverse_hartley(x, out, stat, norm, msg)`: the Hartley transform, the sum of `x(j)` times cos plus sin of `2 pi j k / n`.
- `mdct(x, window, out, stat, msg)` and `imdct(x, window, out, stat, msg)`: the MDCT. `x` has `2n` samples, `window` has `2n` values and `out` has `n` values. `imdct` takes `n` values and gives `2n`.
- `walsh_hadamard(x, out, stat, order, norm, msg)` and `inverse_walsh_hadamard(x, out, stat, order, norm, msg)`: the Walsh-Hadamard transform. The length is a power of two.
- `transform_axes(x, shape, kinds, out, stat, norm, std_dev, variance, msg)`: a different transform on each axis (`RM_AXIS_NONE`, `RM_AXIS_FORWARD`, `RM_AXIS_INVERSE` or `RM_AXIS_REAL`).
- `fft_batch(x, offsets, out, stat, direction, norm, std_dev, variance, msg)`: rows of unequal length.
- `fftfreq(spacing, out, stat, msg)` and `rfftfreq(n, spacing, out, stat, msg)`: frequencies, in 1 / (unit of `spacing`).
- `fftshift(x, shape, axes, stat, msg)` and `ifftshift(x, shape, axes, stat, msg)`: shift the array in place.
- `next_fast_len(n, out, stat, msg)`: the next length that is a product of 2, 3 and 5.
- `polar(value, variance, out, stat, msg)`: amplitude and phase with standard uncertainties (first derivative). It gives an error for a value that is zero within its uncertainty.

Each of these gives `RM_INVALID_INPUT` or `RM_LENGTH` in `stat` for a bad input, as the other functions do. Example: `walsh_hadamard([1, 1, 1, 1], out, stat)` gives `[4, 0, 0, 0]`, and `hartley([1, 0, 0, 0], out, stat)` gives `[1, 1, 1, 1]`. The test `fortran/test/check.f90` runs these checks.

Only double precision (`real(dp)`, `complex(dp)`) is wrapped.

## Release notes

First version: all functions of the C header, with and without uncertainties.

Source: https://github.com/ricemath/ricemath-spectral-core/tree/main/fortran

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
