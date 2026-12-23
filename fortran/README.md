# ricemath_spectral_core for Fortran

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

Choices are integer constants: `direction` is `RM_FORWARD` or `RM_INVERSE`; `norm` is `RM_NORM_BACKWARD`, `RM_NORM_ORTHO` or `RM_NORM_FORWARD`; `kind` is `RM_DCT1` to `RM_DCT4` or `RM_DST1` to `RM_DST4`. The caller gives the `out` array with the right size.

- `dft(x, out, stat, direction, norm, std_dev, variance, msg)`: the direct sum, any length.
- `fft(x, out, stat, direction, norm, std_dev, variance, msg)`: complex transform, any length.
- `rfft(x, out, stat, norm, std_dev, variance, msg)` and `irfft(x, out, stat, norm, std_dev, out_std_dev, msg)`: real transforms.
- `real_transform(x, out, kind, stat, norm, std_dev, out_std_dev, msg)` and `inverse_real_transform(x, out, kind, stat, norm, msg)`: DCT and DST.
- `fftn(x, shape, axes, out, stat, direction, norm, std_dev, variance, msg)`: N-d array in C order, some axes.
- `transform_axes(x, shape, kinds, out, stat, norm, std_dev, variance, msg)`: a different transform on each axis (`RM_AXIS_NONE`, `RM_AXIS_FORWARD`, `RM_AXIS_INVERSE` or `RM_AXIS_REAL`).
- `fft_batch(x, offsets, out, stat, direction, norm, std_dev, variance, msg)`: rows of unequal length.
- `fftfreq(spacing, out, stat, msg)` and `rfftfreq(n, spacing, out, stat, msg)`: frequencies, in 1 / (unit of `spacing`).
- `fftshift(x, shape, axes, stat, msg)` and `ifftshift(x, shape, axes, stat, msg)`: shift the array in place.
- `next_fast_len(n, out, stat, msg)`: the next length that is a product of 2, 3 and 5.
- `polar(value, variance, out, stat, msg)`: amplitude and phase with standard uncertainties (first derivative). It gives an error for a value that is zero within its uncertainty.

Only double precision (`real(dp)`, `complex(dp)`) is wrapped.

## Release notes

First version: all functions of the C header, with and without uncertainties.

Source: https://github.com/ricemath/ricemath-spectral-core/tree/main/fortran
