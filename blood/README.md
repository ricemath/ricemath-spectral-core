# ricemath-spectral-core for Blood

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-core/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-core/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-core/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-core/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-core/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-core/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-core/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-core/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-core/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-core/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-core/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-core/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-core/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-spectral-core/blob/main/blood/README.md)

Fourier transforms with exact output uncertainties, for Blood. It follows the numpy conventions. This package is written in Blood only: it calls no C library and no Rust library. Licence: MIT OR Apache-2.0.

**Blood itself is pre-alpha. It changes often and is not for production use. This package is tested with Blood 0.0.25 only.**

## What it does

The package `ricemath_spectral_core` gives the discrete Fourier transform of any length, the transform of real samples, Hartley, Walsh-Hadamard and MDCT transforms, transforms over several axes, and the frequency helpers of numpy. Each transform has a form with an uncertainty for each result (`_u`) and a form with `f32` numbers (`_f32`). A function has no hidden state. It writes its result into a slice that you give, and it allocates nothing itself.

## Install

Blood has no package registry. Add the package with `blood pkg add`, the Git address, a tag or a full commit, and `--path` for the folder of the package in this repository (see `blood guide packages`):

```sh
blood pkg add github:ricemath/ricemath-spectral-core@FULL_COMMIT --path blood/spectral_core
```

Write `FULL_COMMIT` as the 40-digit hexadecimal commit that you want. A Git URL takes one of `--tag`, `--branch` or `--rev`. Then run `blood pkg lock`. The package has `caps: []`: it needs no access to the host.

## Example

The program below is `blood/example/example.blood`. The gate builds it, runs it, and fails when the code or the output differs from this page.

```blood
namespace example

/// Transform four samples with an uncertainty, then show the error of a bad input.
pub fn main() fails { std.sys.IoError } {
    provide { std.sys.Host } {
        let x = [ricemath_spectral_core.Complex.new(1.0, 0.0), ricemath_spectral_core.Complex.new(2.0, 0.0), ricemath_spectral_core.Complex.new(3.0, 0.0), ricemath_spectral_core.Complex.new(4.0, 0.0)]
        let sd = [ricemath_spectral_core.Complex.new(0.5, 0.0)]
        let out = [ricemath_spectral_core.Complex.zero(); 4]
        let variance = [ricemath_spectral_core.ComplexVariance.zero(); 4]
        let scratch = [ricemath_spectral_core.Complex.zero(); 8]
        let failure = try {
            ricemath_spectral_core.fft_u(x, sd, .Forward, .Backward, mut out, mut variance, mut scratch)?
            ""
        } catch {
            e => ricemath_spectral_core.Error.message(e)
        }
        if failure != "" { std.sys.Stdio.write_out("error: ${failure}\n")? }
        for i in 0..4u64 {
            std.sys.Stdio.write_out("y[${i}] = ${out[i].re} ${out[i].im}, variance ${variance[i].re} ${variance[i].im} ${variance[i].covariance}\n")?
        }
        let bad = [ricemath_spectral_core.Complex.new(-1.0, 0.0)]
        let message = try {
            ricemath_spectral_core.fft_u(x, bad, .Forward, .Backward, mut out, mut variance, mut scratch)?
            "no error"
        } catch {
            e => ricemath_spectral_core.Error.message(e)
        }
        std.sys.Stdio.write_out("error: ${message}\n")?
    }
}
```

Output:

```text
y[0] = 10.0 0.0, variance 1.0 0.0 0.0
y[1] = -2.0 2.0, variance 0.5 0.5 0.0
y[2] = -2.0 0.0, variance 1.0 0.0 0.0
y[3] = -2.0 -2.0, variance 0.5 0.5 0.0
error: std_dev: must be finite and not negative
```

## Errors

A function that can fail has `fails { Error }`. `Error` has three cases: `InvalidInput { name, reason }` (an input breaks a rule), `Length { name, expected, found }` (a slice has the wrong length) and `Overflow { function }` (a value does not fit). `Error.message(e)` gives the text, such as `std_dev: must be finite and not negative`. Use `try { ... } catch { e => ... }` as in the example, or `?` to pass the error on. The program does not stop. A failed call leaves `out` unchanged. The last line of the example output shows the message for a negative `std_dev`.

## Uncertainty

A function with `_u` takes `std_dev`: one standard uncertainty for each sample, or one for all samples, in the unit of the samples. A complex sample has one value for the real part and one for the imaginary part. The result `ComplexVariance` has `re`, `im` and `covariance`: the variance of the real part, the variance of the imaginary part, and their covariance.

## Functions

Complex arrays are slices of `Complex` (`re`, `im`). Each function below also has an `_f32` form that uses `Complex_f32` and `f32`. A function with a scratch slice has a `..._scratch_len` function that says how long the slice must be. The words below are those of the function page of the library.

### fftn_scratch_len

**In plain words:** Tells how long the `scratch` slice must be for fftn and fftn_u.

**Inputs:** `shape`: the length of each axis. `axes`: the axes that you transform.

**Result:** Two lines and the scratch of one line, for the longest of the `axes`. An axis that is not in `shape` counts as 0. For `shape = [3, 4]` and `axes = [0, 1]` the result is `8 + fft_scratch_len(4)`. It saturates at `the largest u64` when it does not fit.

**It fails when:** It never fails.

### fftn

**In plain words:** Finds the frequencies along the axes that you choose of an array with several axes, such as an image or a data cube.

**Inputs:** `x`: the items in C order. `shape`: the length of each axis, each from 1 to 2^32 - 1. `axes`: the axes to transform, in any order, no axis two times. `direction`, `norm`: as for fft. `out`: a slice with the items of the shape. `scratch`: at least fftn_scratch_len`(shape, axes)` items.

**Result:** An array of the same shape. With no axes the result is a copy of `x`. For a `2 × 2` array `[1, 2, 3, 4]`, both axes, `Forward` and `Backward`, `out[0]` is 10 and `out[3]` is 0.

**It fails when:** a length of `shape` is 0 or above 2^32 - 1, or an axis is two times in `axes` or not in the shape (`InvalidInput`). The shape has too many items (`Overflow`); `x` or `out` does not have the items of the shape, or `scratch` is too short (`Length`). A value of `x` is not finite. These errors leave `out` unchanged. A value that grows beyond the float range during the work gives an error that names `x`; `out` then holds part of the work.

### fftn_u

**In plain words:** Does the work of fftn and also gives the variance of each result. Use it when the array has measurement errors.

**Inputs:** `x`, `shape`, `axes`, `out` and `scratch` as for fftn. `std_dev`: one `Complex` for each sample, or one for all. `(direction, norm)`: given as one pair. `variance`: a slice of `ComplexVariance` with the items of the shape.

**Result:** `out` has the same bits as the result of fftn. `variance` is exact. For a `2 × 2` array of `1, 2, 3, 4` with `std_dev` of 1 and both axes, `variance[0].re` is 4.

**It fails when:** fftn fails, or `std_dev` or `variance` has a wrong length or a value that is negative or not finite. The outputs are then unchanged.

### fftfreq

**In plain words:** Lists the frequency of each bin of fft, so that you can label a spectrum.

**Inputs:** `spacing`: the distance between two samples, in the unit of your choice; it is not 0 and finite. `out`: a slice of `N` items, from 1 to 2^32 - 1.

**Result:** `out` holds `0, 1, ..., (n - 1) / 2, -(n / 2), ..., -1`, each divided by `n × spacing`: cycles for each unit of spacing, in the order of NumPy `fftfreq`. For `spacing = 1` and 5 items it is `[0, 0.2, 0.4, -0.4, -0.2]`.

**It fails when:** `out` is empty or has more than 2^32 - 1 items (`Length` naming `out`), or `spacing` is 0 or not finite (`InvalidInput` naming `spacing`). `out` is then unchanged.

### rfftfreq

**In plain words:** Lists the frequency of each bin of rfft, so that you can label a spectrum.

**Inputs:** `n`: the number of samples, from 1 to 2^32 - 1. `spacing`: as for fftfreq. `out`: a slice of `n / 2 + 1` items.

**Result:** `0, 1, ..., n / 2`, each divided by `n × spacing`. For `n = 4` and `spacing = 0.5` it is `[0, 0.5, 1]`.

**It fails when:** `n` is 0 or above 2^32 - 1, or `out` does not have `n / 2 + 1` items (`Length`); `spacing` is 0 or not finite (`InvalidInput`). `out` is then unchanged.

### fftshift

**In plain words:** Moves the zero frequency to the middle of the chosen axes, in place. Use it to draw a spectrum with the lowest frequency in the centre.

**Inputs:** `x`: the items in C order (any type). `shape`: the length of each axis. `axes`: the axes to shift.

**Result:** `x` changed in place. For `[0, 1, 2, 3, -4, -3, -2, -1]`, one axis of length 8, the result is `[-4, -3, -2, -1, 0, 1, 2, 3]`.

**It fails when:** The shape or axes are wrong, as for fftn, or `x` does not have the items of the shape (`Length` naming `x`). `x` is then unchanged.

### ifftshift

**In plain words:** Undoes fftshift: it moves the zero frequency back to the first item of each chosen axis, in place.

**Inputs:** The same as fftshift.

**Result:** `x` changed in place. For `[-2, -1, 0, 1, 2]` the result is `[0, 1, 2, -2, -1]`.

**It fails when:** The same as fftshift.

### dft_direct

**In plain words:** Finds the frequencies in a list of complex samples by the plain definition. Use it for short lists, or to check a fast method.

**Inputs:** `x`: the complex samples, from 1 to 2^32 - 1 items, all finite. `direction`: `Forward` or `Inverse`. `norm`: `Backward`, `Ortho` or `Forward`. `out`: a slice of the same length as `x`.

**Result:** `out[k]` is the scaled sum of `x[n]` times `e^(-+2 pi i n k / N)` for each `k`. `out` holds `N` complex bins.

**It fails when:** `x` is empty or has more than 2^32 - 1 items, `out` has another length than `x`, or `x` is not finite. `out` is then unchanged.

### dft_direct_u

**In plain words:** Does the work of dft_direct and also gives the uncertainty of each result. Use it when the samples have measurement errors.

**Inputs:** `x`, `direction`, `norm` and `out` as for dft_direct. `std_dev`: one `Complex` for each sample, or one for all samples: the standard uncertainty of the real part and of the imaginary part. Each value is finite and not negative. `variance`: a slice of `ComplexVariance` with the length of `x`.

**Result:** `out` has the same bits as the result of dft_direct. `variance[k]` holds the variance of the real part, the variance of the imaginary part and their covariance for bin `k`.

**It fails when:** dft_direct fails, `std_dev` has a wrong length or a value that is negative or not finite, or `variance` has a wrong length. The outputs are then unchanged.

### fft_scratch_len

**In plain words:** Tells how long the `scratch` slice must be for fft, rfft, irfft and their `_u` forms.

**Inputs:** `n`: the number of samples.

**Result:** `n` items for the result, plus `n` items for a table of roots when `n` has only the factors 2, 3 and 5. Other lengths use the work of Bluestein's method instead. For 8 the result is 16. For 7 it is more than 7. The value saturates at `the largest u64` when it does not fit.

**It fails when:** It never fails.

### next_fast_len

**In plain words:** Finds the next length, not below `n`, that a fast transform likes best.

**Inputs:** `n`: a length of at least 1.

**Result:** The smallest product of 2, 3 and 5 that is not below `n`. For 13 it is 15; for 1025 it is 1080.

**It fails when:** `n` is 0 (`InvalidInput` naming `n`), or the result does not fit in `u64` (`Overflow`).

### fft

**In plain words:** Finds which frequencies a list of complex samples contains, for a list of any length. This is the main Fourier transform of the library.

**Inputs:** `x`: the complex samples, from 1 to 2^32 - 1 items, all finite. `direction`: `Forward` or `Inverse`. `norm`: `Backward`, `Ortho` or `Forward`. `out`: a slice with the length of `x`. `scratch`: a slice of at least fft_scratch_len`(x.len())` items.

**Result:** `out[k]` is the scaled sum of `x[j]` times `e^(-+2 pi i j k / N)`. For `[1, 2, 4]` with `Forward` and `Backward`, `out[0]` is 7.

**It fails when:** `x` is empty or has more than 2^32 - 1 items, `out` has another length than `x`, `scratch` is too short (`Length`), or a value of `x` is not finite (`InvalidInput` naming `x`). `out` is then unchanged.

### fft_u

**In plain words:** Does the work of fft and also gives the variance of each result. Use it when the samples have measurement errors.

**Inputs:** `x`, `direction`, `norm`, `out` and `scratch` as for fft. `std_dev`: one `Complex` for each sample, or one for all samples (real and imaginary part), finite and not negative. `variance`: a slice of `ComplexVariance` with the length of `x`.

**Result:** `out` has the same bits as the result of fft. `variance[k]` is exact. For `x = [1, 2]` with `std_dev = [3, 4]` and `Backward`, `variance[0].re` is 25.

**It fails when:** fft fails, `std_dev` or `variance` has a wrong length, or a value of `std_dev` is negative or not finite. The outputs are then unchanged.

### rfft

**In plain words:** Finds the frequencies in a list of real samples, such as sensor readings. It gives only the bins from frequency 0 up, because the other bins mirror them.

**Inputs:** `x`: the real samples, from 1 to 2^32 - 1 items, all finite. `norm`: `Backward`, `Ortho` or `Forward`. `out`: a slice of `x.len() / 2 + 1` complex items. `scratch`: at least fft_scratch_len`(x.len())` items.

**Result:** The `N / 2 + 1` bins from frequency 0 up. The imaginary part of bin 0, and of bin `N / 2` for an even `N`, is 0. For `[1, 2, 3, 4]` with `Backward`, bin 0 is 10 and bin 2 is -2.

**It fails when:** `x` is empty or has more than 2^32 - 1 items, `out` does not have `x.len() / 2 + 1` items, `scratch` is too short (`Length`), or a value of `x` is not finite (`InvalidInput` naming `x`). `out` is then unchanged.

### rfft_u

**In plain words:** Does the work of rfft and also gives the variance of each bin. Use it when the real samples have measurement errors.

**Inputs:** `x`, `norm`, `out` and `scratch` as for rfft. `std_dev`: one real value for each sample, or one for all samples, finite and not negative. `variance`: a slice of `ComplexVariance` with `x.len() / 2 + 1` items.

**Result:** `out` has the same bits as the result of rfft. `variance` has one item for each bin and is exact. For `x = [1, 2]` and `std_dev = [0.5]`, `variance[0].re` is 0.5.

**It fails when:** rfft fails, `std_dev` or `variance` has a wrong length, or a value of `std_dev` is negative or not finite. The outputs are then unchanged.

### irfft

**In plain words:** Goes back from the bins of rfft to the real samples.

**Inputs:** `x`: `N / 2 + 1` complex bins, all finite, where `N` is `out.len()`. `norm`: `Backward`, `Ortho` or `Forward`. `out`: a slice of `N` real items, from 1 to 2^32 - 1. `scratch`: at least fft_scratch_len`(N)` items.

**Result:** The `N` real samples. For bins `[10, -2 + 2i, -2]`, `Backward` and `N = 4` the result is `[1, 2, 3, 4]`.

**It fails when:** `out` is empty or has more than 2^32 - 1 items, `x` does not have `out.len() / 2 + 1` items, `scratch` is too short (`Length`), or a value of `x` is not finite (`InvalidInput` naming `x`). `out` is then unchanged.

### irfft_u

**In plain words:** Does the work of irfft and also gives the standard uncertainty of each sample. Use it when the bins have errors.

**Inputs:** `x`, `norm`, `out` and `scratch` as for irfft. `std_dev`: one `Complex` for each bin, or one for all bins, finite and not negative. `out_std_dev`: a slice with the length of `out`.

**Result:** `out` has the same bits as the result of irfft. `out_std_dev` holds the exact standard uncertainty of each sample. For bins `[2, 1]`, `std_dev = [0.5]` and `Forward`, `out[0]` is 3 and `out_std_dev[0]` is the square root of 0.5.

**It fails when:** irfft fails, `std_dev` or `out_std_dev` has a wrong length, or a value of `std_dev` is negative or not finite. The outputs are then unchanged.

### transform_axes_scratch_len

**In plain words:** Tells how long the `scratch` slice must be for transform_axes and transform_axes_u.

**Inputs:** `shape`: the length of each axis. `kinds`: the `AxisKind` of each axis.

**Result:** Four lines and the work of one line, for the axis that needs the most. An axis with `None` needs nothing. A `kinds` list of the wrong length counts the axes that it has. The value saturates at `the largest u64`. For `shape = [3, 4]` with `[None, Fourier(Forward)]` the result is at least 16.

**It fails when:** It never fails.

### transform_axes

**In plain words:** Applies a different transform on each axis of an array: a Fourier transform on one axis, a cosine transform on another, none on a third.

**Inputs:** `x`: complex items in C order. `shape`: the length of each axis. `kinds`: one `AxisKind` for each axis. `norm`: `Backward`, `Ortho` or `Forward`. `out`: a slice with the items of the shape. `scratch`: at least transform_axes_scratch_len`(shape, kinds)` items.

**Result:** An array of the same shape. For a `2 × 2` array `[1, 2, 3, 4]` with `[Fourier(Forward), Real(Dct2)]` and `Backward`, `out[0]` is 20.

**It fails when:** a length of `shape` is 0 or above 2^32 - 1, a Fourier length is too long, or a value of `x` is not finite (`InvalidInput`); `kinds` has another length than `shape`, `Dct1` has fewer than two samples, `x` or `out` does not have the items of the shape, or `scratch` is short (`Length`). The shape has too many items (`Overflow`). `out` is then unchanged.

### transform_axes_u

**In plain words:** Does the work of transform_axes and also gives the variance of each result. Use it when the array has measurement errors.

**Inputs:** `x`, `shape`, `kinds`, `norm`, `out` and `scratch` as for transform_axes. `std_dev`: one `Complex` for each sample, or one for all. `variance`: a slice of `ComplexVariance` with the items of the shape.

**Result:** `out` has the same bits as the result of transform_axes. `variance` is exact. For the `2 × 2` array of `1, 2, 3, 4` with `[Fourier(Forward), None]`, `std_dev` of 1 and `Backward`, `variance[0].re` is 2.

**It fails when:** transform_axes fails, `std_dev` has a wrong length or a value that is negative or not finite, or `variance` has a wrong length. The outputs are then unchanged.

### fft_batch_scratch_len

**In plain words:** Tells how long the `scratch` slice must be for fft_batch and fft_batch_u.

**Inputs:** `offsets`: the row boundaries, as for fft_batch.

**Result:** The scratch of the longest row. For `offsets = [0, 2, 7]` it equals fft_scratch_len`(5)`. It saturates at `the largest u64`; a falling list counts the rows that it has.

**It fails when:** It never fails.

### fft_batch

**In plain words:** Transforms many rows of unequal length in one call. Each row gets its own Fourier transform.

**Inputs:** `x`: all the rows, one after the other. `offsets`: row `i` is `x[offsets[i]..offsets[i + 1]]`. The offsets start at 0, do not fall, and end at the length of `x`. `direction`, `norm`: as for fft. `out`: a slice with the length of `x`. `scratch`: at least fft_batch_scratch_len`(offsets)` items.

**Result:** `out` holds the transform of each row in the place of that row. An empty row gives an empty row. For `x = [1, 2, 3]` and `offsets = [0, 2, 2, 3]`, the results are `[3, -1]`, an empty row and `[3]`.

**It fails when:** `offsets` break the rules above or a row is longer than 2^32 - 1, or a value of `x` is not finite (`InvalidInput`); `out` has another length than `x`, or `scratch` has fewer than fft_batch_scratch_len items (`Length`). `out` is then unchanged.

### fft_batch_u

**In plain words:** Does the work of fft_batch and also gives the variance of each result. Use it when the samples have measurement errors.

**Inputs:** `x`, `offsets`, `direction`, `norm`, `out` and `scratch` as for fft_batch. `std_dev`: one `Complex` for each sample, or one for all. `variance`: a slice of `ComplexVariance` with the length of `x`.

**Result:** `out` has the same bits as fft_batch. Each row has the result of fft_u on that row alone. For `x = [1, 2]`, `offsets = [0, 2]` and `std_dev` of 1, `variance[0].re` is 2.

**It fails when:** fft_batch fails, `std_dev` has a wrong length or a value that is negative or not finite, or `variance` has a wrong length.

### rfftn_scratch_len

**In plain words:** Tells how long the `scratch` slice must be for rfftn and rfftn_u.

**Inputs:** `shape`: the length of each axis. `axes`: the axes that you transform.

**Result:** The same number as fftn_scratch_len. For `shape = [3, 4]` and `axes = [0, 1]` it is `8 + fft_scratch_len(4)`.

**It fails when:** It never fails.

### irfftn_scratch_len

**In plain words:** Tells how long the `scratch` slice must be for irfftn and irfftn_u.

**Inputs:** `shape`: the length of each axis of the real array. `axes`: the axes that you transform.

**Result:** The items of the half spectrum, plus rfftn_scratch_len. For `shape = [3, 4]` and `axes = [0, 1]` it is `9 + fftn_scratch_len([3, 4], [0, 1])`. It saturates at `the largest u64`.

**It fails when:** It never fails.

### rfftn

**In plain words:** Finds the frequencies along the axes that you choose of a real array, such as an image or a volume. It gives only the half of the spectrum that is not redundant, so it needs about half the memory of fftn.

**Inputs:** `x`: the real items in C order. `shape`: the length of each axis, each from 1 to 2^32 - 1. `axes`: the axes to transform, at least one, no axis two times. The last axis in `axes` is the real axis. `norm`: as for fft. `out`: a slice of `Complex` with the items of the half spectrum. `scratch`: at least rfftn_scratch_len`(shape, axes)` items.

**Result:** The array has the shape of `x`, except that the real axis of length `n` has `n / 2 + 1` bins. The values are those of fftn on the same data. For a `2 × 2` array `[1, 2, 3, 4]` and both axes, `out[0]` is 10 and `out[1]` is -2.

**It fails when:** a length of `shape` is 0 or above 2^32 - 1, `axes` is empty, an axis is two times in `axes` or not in the shape, or a value of `x` is not finite (`InvalidInput`). The shape has too many items (`Overflow`); `x` or `out` does not have its items, or `scratch` is too short (`Length`). These errors leave `out` unchanged.

### rfftn_u

**In plain words:** Does the work of rfftn and also gives the variance of each result. Use it when the real array has measurement errors.

**Inputs:** `x`, `shape`, `axes`, `norm`, `out` and `scratch` as for rfftn. `std_dev`: one real value for each sample, or one for all. `variance`: a slice of `ComplexVariance` with the items of the half spectrum.

**Result:** `out` has the same bits as the result of rfftn. `variance` is exact. With `std_dev` of 0 it is 0 everywhere. For a `2 × 2` array `[1, 2, 3, 4]` with `std_dev` of 0.5, `variance[0].re` is 1.

**It fails when:** rfftn fails, or `std_dev` or `variance` has a wrong length or a value that is negative or not finite. The outputs are then unchanged.

### irfftn

**In plain words:** Goes back from the half spectrum of rfftn to the real array.

**Inputs:** `x`: the half spectrum in C order. `shape`: the length of each axis of the real result, so the real length is given, not guessed. `axes`, `norm` as for rfftn. `out`: a real slice with the items of `shape`. `scratch`: at least irfftn_scratch_len`(shape, axes)` items.

**Result:** The real array. With the same `norm` it undoes rfftn for odd and for even lengths. For the bins of rfftn of `[1, 2, 3, 4]` on a `2 × 2` array it gives `[1, 2, 3, 4]`.

**It fails when:** the same cases as rfftn, with `x` of the length of the half spectrum and `out` of the length of `shape`. The imaginary part of the bins 0 and `n / 2` of the real axis is not used. `out` is unchanged on an error.

### irfftn_u

**In plain words:** Does the work of irfftn and also gives the standard uncertainty of each sample. Use it when the bins have errors.

**Inputs:** `x`, `shape`, `axes`, `norm`, `out` and `scratch` as for irfftn. `std_dev`: one `Complex` for each bin of the half spectrum, or one for all. `out_std_dev`: a real slice with the items of `shape`.

**Result:** `out` has the same bits as the result of irfftn. `out_std_dev` is exact. With `std_dev` of 0 it is 0 everywhere.

**It fails when:** irfftn fails, or `std_dev` or `out_std_dev` has a wrong length or a value that is negative or not finite. The outputs are then unchanged.

### hartley

**In plain words:** Computes the discrete Hartley transform. It is like the Fourier transform but real.

**Inputs:** `x`: real samples, at least 1, all finite. `norm`. `out`: a slice with the length of `x`.

**Result:** `out[k]` is the sum over `j` of `x[j] * (cos(2*pi*j*k/n) + sin(2*pi*j*k/n))`. `Backward` does not scale, `Forward` scales by `1/n` and `Ortho` by `1/sqrt(n)`. With `Ortho` the sum of squares does not change. For `[1, 2]` the result is `[3, -1]`.

**It fails when:** `x` is empty or not finite, or `out` has another length than `x`.

### mdct

**In plain words:** Computes the modified discrete cosine transform of a block of `2N` samples. It gives `N` coefficients.

**Inputs:** `x`: `2N` finite samples, with `N` at least 1. `window`: `2N` finite values chosen by the caller. `out`: a slice of length `N`.

**Result:** `out[k]` is the sum over `n` of `window[n] * x[n] * cos(pi/N * (n + 1/2 + N/2) * (k + 1/2))`.

**It fails when:** `x` has zero or an odd length, `window` has another length than `x`, `out` does not have length `N`, or a value is not finite.

### walsh_hadamard

**In plain words:** Computes the Walsh-Hadamard transform: sums and differences of the samples, with only plus and minus signs.

**Inputs:** `x`: finite samples, with a length that is a power of two. `order`: `Natural` or `Sequency` (rows sorted by the number of sign changes). `norm`: `Backward` (no scale), `Forward` (`1/n`) or `Ortho` (`1/sqrt(n)`). `out`: a slice with the length of `x`.

**Result:** In natural order `out[k]` is the sum over `j` of `(-1)^popcount(j AND k) * x[j]`. For `[1, 2, 3, 4]` the natural result is `[10, -2, -4, 0]` and the sequency result is `[10, -4, 0, -2]`.

**It fails when:** `x` is empty, not finite, or its length is not a power of two (all name `x`), or `out` has another length than `x`.

The forms `inverse_hartley`, `hartley_u`, `inverse_walsh_hadamard`, `walsh_hadamard_u`, `inverse_walsh_hadamard_u`, `imdct`, `mdct_u` and `imdct_u` are described with `hartley`, `walsh_hadamard` and `mdct` on the function page of the library.

## Not in this language

Not in this language: `polar` and `polar_f32` (the phase needs atan2, and Blood 0.0.25 gives another NaN payload than the Rust library for atan2); `real_scratch_len`, `real_transform`, `inverse_real_transform` and `real_transform_u` with their f32 forms (the cosine and sine transforms of one axis are not ported: use transform_axes for them); the number forms with the endings `_ratio`, `_i64`, `_u` and `_propagate` (they need the shared number types as a Blood package).

## Release notes

This is the first release of the Blood package. It has the Fourier, real, Hartley, Walsh-Hadamard, MDCT, multi-axis and mixed-axis functions, and their `_u` and `_f32` forms, with the same bits as the Rust library on the table of the gate. The faults of the Blood compiler that the package works around are in [blood/COMPILER-BUGS.md](https://github.com/ricemath/ricemath-spectral-core/blob/main/blood/COMPILER-BUGS.md).

## Source

The source is in [blood/](https://github.com/ricemath/ricemath-spectral-core/blob/main/blood/).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
