# ricemath-spectral-core for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-core/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-core/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-core/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-core/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-core/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-core/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-core/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-core/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-core/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-core/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-core/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-core/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-core/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-spectral-core/blob/main/blood/README.md)

This library finds the frequencies in a list of numbers.
It has Fourier, cosine and sine transforms, with output uncertainties.
It works with arrays of any length and arrays with several axes.
It follows the NumPy scale and bin conventions.

Languages: [Rust](https://github.com/ricemath/ricemath-spectral-core) · [C](../docs/c-api.md) · [Python](../python/README.md) · [JavaScript](../wasm/js/README.md) · COBOL

## Install and build

Use GnuCOBOL 3 or later, a C compiler, and Rust with Cargo.
Build the C library from this source tree. Nothing is published yet.
Keep `cobol/copy/`, `cobol/include/`, and the C header in the source tree.
The call header includes the C header by its relative path.
Link your program to the static C library.
The COBOL runtime and the C library must have the same target ABI.

From the source root:

```sh
cargo build --offline --locked --release --manifest-path capi/Cargo.toml
cobc -x -free -Wall -Werror -fno-gen-c-decl-static-call \
  -A "-include $PWD/cobol/include/rm-calls.h" \
  -I cobol/copy cobol/examples/fft.cob \
  target/release/libricemath_spectral_core_capi.a -ldl -lpthread -lm \
  -o target/cobol-example
target/cobol-example
```

The call header gives the C compiler exact function declarations.
Its macros cast COBOL buffer addresses to the C pointer types.
They do not add C wrapper functions.
Keep the `-fno-gen-c-decl-static-call` and `-A` options.
They prevent C argument promotion for a `COMP-1` scalar.
Without them, `fftfreq_f32` and `rfftfreq_f32` receive the wrong spacing.
For shared linking, replace the archive with
`-L target/release -lricemath_spectral_core_capi`.
Make the shared library available to the system library loader.

`rm-arguments.cpy` uses the native width of `size_t`.
It is 8 bytes in the supplied copybook.
For another target, run `python3 cobol/generate.py` with a Python
interpreter for that target before you compile.
Use `python3 cobol/generate.py --check` to check the copybooks.

## Complete example

Save this as `spectrum.cob`. Use its path in the build command above.
It transforms four samples into four frequency bins.
Each output line has a real part and an imaginary part.

```cobol
identification division.
program-id. spectrum.
data division.
working-storage section.
copy "rm-constants.cpy".
copy "rm-arguments.cpy".
copy "rm-detail.cpy" replacing ==rm-detail== by ==error-detail==
    ==rm-kind== by ==error-kind==.
01 samples.
   02 sample occurs 4.
      03 sample-re comp-2.
      03 sample-im comp-2.
01 spectrum-values.
   02 bin occurs 4.
      03 bin-re comp-2.
      03 bin-im comp-2.
01 workspace.
   02 work-value occurs 128.
      03 work-re comp-2.
      03 work-im comp-2.
01 i binary-long.
01 shown-re pic -(4)9.999.
01 shown-im pic -(4)9.999.
procedure division.
    initialize samples spectrum-values
    perform varying i from 1 by 1 until i > 4
        move i to sample-re(i)
    end-perform
    set rm-x to address of samples
    set rm-out to address of spectrum-values
    set rm-scratch to address of workspace
    set rm-detail to address of error-detail
    move 4 to rm-n rm-x-len rm-out-len
    move 128 to rm-scratch-len
    move rm-forward to rm-direction
    move rm-norm-backward to rm-norm
    perform rm-fft-scratch-len
    if rm-size-result > rm-scratch-len
        display "Scratch buffer is too small"
        move 1 to return-code
        goback
    end-if
    perform rm-fft
    if rm-status not = rm-ok
        display "Error: " rm-status " " rm-argument " " rm-reason
        move 1 to return-code
        goback
    end-if
    perform varying i from 1 by 1 until i > 4
        move bin-re(i) to shown-re
        move bin-im(i) to shown-im
        display function trim(shown-re) " " function trim(shown-im)
    end-perform
    move 0 to return-code
    goback.
copy "rm-calls.cpy".
```

Output:

```text
10.000 0.000
-2.000 2.000
-2.000 0.000
-2.000 -2.000
```

## Arrays and calls

Copy `rm-constants.cpy` and `rm-arguments.cpy` into working storage.
Copy `rm-calls.cpy` after the main procedure.
Set each pointer with `SET rm-x TO ADDRESS OF samples`, for example.
Set the count of items in `rm-x-len`.
Then use `PERFORM rm-fft`, or the paragraph for another function.
Each paragraph calls the C function with `CALL STATIC`.
All arguments are `BY VALUE`: pointers hold addresses of arrays.
C output pointers also hold the addresses of caller buffers.
Set every argument used by a paragraph before you perform it.
The paragraphs share argument fields. Use separate program instances for concurrent calls.

A `double` is `COMP-2`. A `float` is `COMP-1`.
The C forms with `_ratio` and `_i64` have no COBOL call paragraph.
The forms of this language come with its own task.
The coverage check requires these reasons in `docs/language-coverage.md`.
An `int32_t` is `BINARY-LONG SIGNED`.
A `size_t` is an unsigned native binary integer with the target pointer width.
A complex array has consecutive real and imaginary fields for each item.
Counts measure items, not bytes or individual real fields.
`shape`, `axes`, and `offsets` are arrays of `size_t`.
Their indices are zero based, even though COBOL subscripts start at one.
The last index of an array changes fastest (C order).
Input and output arrays must not overlap.
A pointer can be null only if its count is zero.

Struct copybooks are `rm-c64.cpy`, `rm-c32.cpy`,
`rm-variance64.cpy`, `rm-variance32.cpy`,
`rm-polar64.cpy`, `rm-polar32.cpy`, and `rm-detail.cpy`.
Use `COPY ... REPLACING` to give a struct a new group name.
Qualify or replace field names if they occur in other groups.
For example, replace `rm-kind` in a detail struct, as above.
A variance has real variance, imaginary variance, and covariance.
A polar struct has amplitude, amplitude uncertainty, phase, and phase uncertainty.
Phase is in radians.

## Errors

Read `rm-status` after each transform call.
Zero (`rm-ok`) means success. Other status values mean an error.
The process continues after an error. Outputs stay unchanged.
`rm-detail` points to a detail struct, or is null.
Its `rm-kind` is the status. `rm-argument` names the input.
`rm-reason` explains the error. The strings end at the first zero byte.
The example shows how to display them.

| Status | Meaning |
| --- | --- |
| 0 | Success |
| 1 | Invalid input, such as a negative uncertainty |
| 2 | Wrong array length |
| 3 | Integer overflow |
| 4 | Null pointer with a nonzero length |
| 5 | Internal error |

The five scratch helpers return `rm-size-result`, rather than a status.
It is a count of complex workspace items. Invalid input returns zero.
Use `fft_scratch_len` for `fft`, `rfft`, and `irfft`.
Use the matching helper for real, N-d, mixed, and batch transforms.
Allocate that many complex items before the transform call.

## Function names and inputs

Each name below has the C prefix `rm_spectralcore_`.
The COBOL paragraph has the prefix `rm-` and hyphens in place of underscores.
For example, `fft_u` is `PERFORM rm-fft-u`.
Every transform also has an `_f32` form for `COMP-1` arrays.
For those calls, use `rm-spacing32` for a spacing scalar.
Other arguments use the same fields with the appropriate array type.
`next_fast_len` and scratch helpers have no `_f32` form.

All inputs must be finite. Length and scratch rules follow the C header.
`direction` is `rm-forward` or `rm-inverse`.
`norm` is `rm-norm-backward`, `rm-norm-ortho`, or `rm-norm-forward`.
Backward scales the inverse by `1/N`. Forward scales the forward call.
Ortho scales both by `1/sqrt(N)`.
Real kinds are `rm-dct1` through `rm-dct8` and `rm-dst1` through `rm-dst8`.
`order` is `rm-walsh-natural` or `rm-walsh-sequency`.
Axis kinds are `rm-axis-none`, `rm-axis-forward`, `rm-axis-inverse`,
or `rm-axis-real` plus a real kind. There are at most `rm-max-axes` axes.

The `_u` forms add `std_dev` and its count.
Give one standard uncertainty for each sample, or one for all samples.
For a complex sample, give one for each real and imaginary part.
Each uncertainty is finite and not negative, in the unit of the samples.
Errors of separate samples are independent.
Complex output uses a `variance` array and its count.
Its fields have squared sample units.
Real output uses `out_std_dev` and its count, in the output unit.
The value part has the same bits as the plain call.

### dft_direct

**In plain words:** Finds the frequencies in a list of complex samples by the plain definition. Use it for short lists, or to check a fast method.

**Inputs:** `x`: the complex samples, from 1 to 2^32 - 1 items, all finite. `direction`: `Forward` or `Inverse`. `norm`: `Backward`, `Ortho` or `Forward`. `out`: a slice of the same length as `x`.

**Result:** `out[k]` is the scaled sum of `x[n]` times `e^(-+2 pi i n k / N)` for each `k`. `out` holds `N` complex bins.

### dft_direct_u

**In plain words:** Does the work of dft_direct and also gives the uncertainty of each result. Use it when the samples have measurement errors.

**Inputs:** `x`, `direction`, `norm` and `out` as for dft_direct. `std_dev`: one `Complex` for each sample, or one for all samples: the standard uncertainty of the real part and of the imaginary part. Each value is finite and not negative. `variance`: a slice of `ComplexVariance` with the length of `x`.

**Result:** `out` has the same bits as the result of dft_direct. `variance[k]` holds the variance of the real part, the variance of the imaginary part and their covariance for bin `k`.

### polar

**Direct CALL is unavailable.** Both `rm_spectralcore_polar` and
`rm_spectralcore_polar_f32` take C structs by value.
GnuCOBOL cannot pass those aggregates with `BY VALUE`.
Use a C adapter if you need these two functions. No adapter is supplied.

**In plain words:** Turns a complex result and its variance into an amplitude and a phase, each with an uncertainty. Use it to read a bin as a size and an angle.

**Inputs:** `value`: a finite `Complex`. `variance`: a `ComplexVariance` with finite values, where the two variances are not negative.

**Result:** A `Polar` with `amplitude`, `amplitude_std_dev`, `phase` in radians from `-pi` to `pi`, and `phase_std_dev` in radians. For `3 + 4i` with variances `0.01` and covariance `0`, the amplitude is 5 and its standard uncertainty is 0.1.

### fft_scratch_len

**In plain words:** Tells how long the `scratch` slice must be for fft, rfft, irfft and their `_u` forms.

**Inputs:** `n`: the number of samples.

**Result:** `n` items, plus the work of Bluestein's method when `n` has a prime factor above 5. For 8 the result is 8; for 7 it is more than 7. The value saturates at `usize::MAX` when it does not fit.

### next_fast_len

**In plain words:** Finds the next length, not below `n`, that a fast transform likes best.

**Inputs:** `n`: a length of at least 1.

**Result:** The smallest product of 2, 3 and 5 that is not below `n`. For 13 it is 15; for 1025 it is 1080.

### fft

**In plain words:** Finds which frequencies a list of complex samples contains, for a list of any length. This is the main Fourier transform of the library.

**Inputs:** `x`: the complex samples, from 1 to 2^32 - 1 items, all finite. `direction`: `Forward` or `Inverse`. `norm`: `Backward`, `Ortho` or `Forward`. `out`: a slice with the length of `x`. `scratch`: a slice of at least fft_scratch_len`(x.len())` items.

**Result:** `out[k]` is the scaled sum of `x[j]` times `e^(-+2 pi i j k / N)`. For `[1, 2, 4]` with `Forward` and `Backward`, `out[0]` is 7.

### fft_u

**In plain words:** Does the work of fft and also gives the variance of each result. Use it when the samples have measurement errors.

**Inputs:** `x`, `direction`, `norm`, `out` and `scratch` as for fft. `std_dev`: one `Complex` for each sample, or one for all samples (real and imaginary part), finite and not negative. `variance`: a slice of `ComplexVariance` with the length of `x`.

**Result:** `out` has the same bits as the result of fft. `variance[k]` is exact. For `x = [1, 2]` with `std_dev = [3, 4]` and `Backward`, `variance[0].re` is 25.

### rfft

**In plain words:** Finds the frequencies in a list of real samples, such as sensor readings. It gives only the bins from frequency 0 up, because the other bins mirror them.

**Inputs:** `x`: the real samples, from 1 to 2^32 - 1 items, all finite. `norm`: `Backward`, `Ortho` or `Forward`. `out`: a slice of `x.len() / 2 + 1` complex items. `scratch`: at least fft_scratch_len`(x.len())` items.

**Result:** The `N / 2 + 1` bins from frequency 0 up. The imaginary part of bin 0, and of bin `N / 2` for an even `N`, is 0. For `[1, 2, 3, 4]` with `Backward`, bin 0 is 10 and bin 2 is -2.

### rfft_u

**In plain words:** Does the work of rfft and also gives the variance of each bin. Use it when the real samples have measurement errors.

**Inputs:** `x`, `norm`, `out` and `scratch` as for rfft. `std_dev`: one real value for each sample, or one for all samples, finite and not negative. `variance`: a slice of `ComplexVariance` with `x.len() / 2 + 1` items.

**Result:** `out` has the same bits as the result of rfft. `variance` has one item for each bin and is exact. For `x = [1, 2]` and `std_dev = [0.5]`, `variance[0].re` is 0.5.

### irfft

**In plain words:** Goes back from the bins of rfft to the real samples.

**Inputs:** `x`: `N / 2 + 1` complex bins, all finite, where `N` is `out.len()`. `norm`: `Backward`, `Ortho` or `Forward`. `out`: a slice of `N` real items, from 1 to 2^32 - 1. `scratch`: at least fft_scratch_len`(N)` items.

**Result:** The `N` real samples. For bins `[10, -2 + 2i, -2]`, `Backward` and `N = 4` the result is `[1, 2, 3, 4]`.

### irfft_u

**In plain words:** Does the work of irfft and also gives the standard uncertainty of each sample. Use it when the bins have errors.

**Inputs:** `x`, `norm`, `out` and `scratch` as for irfft. `std_dev`: one `Complex` for each bin, or one for all bins, finite and not negative. `out_std_dev`: a slice with the length of `out`.

**Result:** `out` has the same bits as the result of irfft. `out_std_dev` holds the exact standard uncertainty of each sample. For bins `[2, 1]`, `std_dev = [0.5]` and `Forward`, `out[0]` is 3 and `out_std_dev[0]` is the square root of 0.5.

### real_scratch_len

**In plain words:** Tells how long the `scratch` slice must be for the real transform functions.

**Inputs:** `n`: the number of samples. `kind`: a `RealKind`.

**Result:** The number of complex items of scratch. For 4 samples of `Dct2` it is 24. The value saturates at `usize::MAX` when it does not fit. A sample count that is not valid is rejected by the transform functions, not by this one.

### real_transform

**In plain words:** Computes a cosine or sine transform of real samples. The result is real.

**Inputs:** `x`: real samples, at least 1 (at least 2 for `Dct1`), all finite, with a Fourier length that fits in 32 bits. `kind`: one of `Dct1` to `Dct4`, `Dst1` to `Dst4`. `norm`: `Backward`, `Ortho` or `Forward`. `out`: a slice with the length of `x`. `scratch`: at least real_scratch_len`(n, kind)` complex items.

**Result:** The kernel is `2*cos(pi*(j+a)*(k+b)/d)` or `2*sin(...)`. The offsets `(a, b)` are `(0, 0)`, `(1/2, 0)`, `(0, 1/2)`, `(1/2, 1/2)` for cosine types I to IV, and `(1, 1)`, `(1/2, 1)`, `(1, 1/2)`, `(1/2, 1/2)` for sine types I to IV. `d` is `n-1` for `Dct1`, `n+1` for `Dst1` and `n` otherwise. `Backward` has no scale, `Forward` divides by `2*d`, and `Ortho` divides by `sqrt(2*d)` with the endpoint factors that make the matrix orthogonal. For `[1, 2]` with `Dct2` and `Backward`, `out[0]` is 6.

### inverse_real_transform

**In plain words:** Undoes real_transform: it gives back the samples from the coefficients. Use the same `kind` and `norm` as for the forward call.

**Inputs:** The same as real_transform: `x` holds the coefficients.

**Result:** The samples. For `[3, -1]` with `Dct1` and `Backward` the result is `[1, 2]`.

### real_transform_u

**In plain words:** Does the work of real_transform and also gives the standard uncertainty of each coefficient. Use it when the samples have errors.

**Inputs:** `x`, `kind`, `norm`, `out` and `scratch` as for real_transform. `std_dev`: one real value for each sample, or one for all, finite and not negative. `std_out`: a slice with the length of `x`.

**Result:** `out` has the same bits as real_transform. `std_out[k]` is the exact standard uncertainty of `out[k]`. Zero uncertainties give zero. For `[1, 2]` with `std_dev = [0]` and `Dct2` and `Ortho`, `std_out` is `[0, 0]`.

### fftn_scratch_len

**In plain words:** Tells how long the `scratch` slice must be for fftn and fftn_u.

**Inputs:** `shape`: the length of each axis. `axes`: the axes that you transform.

**Result:** Two lines and the scratch of one line, for the longest of the `axes`. An axis that is not in `shape` counts as 0. For `shape = [3, 4]` and `axes = [0, 1]` the result is `8 + fft_scratch_len(4)`. It saturates at `usize::MAX` when it does not fit.

### fftn

**In plain words:** Finds the frequencies along the axes that you choose of an array with several axes, such as an image or a data cube.

**Inputs:** `x`: the items in C order. `shape`: the length of each axis, each from 1 to 2^32 - 1. `axes`: the axes to transform, in any order, no axis two times. `direction`, `norm`: as for fft. `out`: a slice with the items of the shape. `scratch`: at least fftn_scratch_len`(shape, axes)` items.

**Result:** An array of the same shape. With no axes the result is a copy of `x`. For a `2 × 2` array `[1, 2, 3, 4]`, both axes, `Forward` and `Backward`, `out[0]` is 10 and `out[3]` is 0.

### fftn_u

**In plain words:** Does the work of fftn and also gives the variance of each result. Use it when the array has measurement errors.

**Inputs:** `x`, `shape`, `axes`, `out` and `scratch` as for fftn. `std_dev`: one `Complex` for each sample, or one for all. `(direction, norm)`: given as one pair. `variance`: a slice of `ComplexVariance` with the items of the shape.

**Result:** `out` has the same bits as the result of fftn. `variance` is exact. For a `2 × 2` array of `1, 2, 3, 4` with `std_dev` of 1 and both axes, `variance[0].re` is 4.

### fftfreq

**In plain words:** Lists the frequency of each bin of fft, so that you can label a spectrum.

**Inputs:** `spacing`: the distance between two samples, in the unit of your choice; it is not 0 and finite. `out`: a slice of `N` items, from 1 to 2^32 - 1.

**Result:** `out` holds `0, 1, ..., (n - 1) / 2, -(n / 2), ..., -1`, each divided by `n × spacing`: cycles for each unit of spacing, in the order of NumPy `fftfreq`. For `spacing = 1` and 5 items it is `[0, 0.2, 0.4, -0.4, -0.2]`.

### rfftfreq

**In plain words:** Lists the frequency of each bin of rfft, so that you can label a spectrum.

**Inputs:** `n`: the number of samples, from 1 to 2^32 - 1. `spacing`: as for fftfreq. `out`: a slice of `n / 2 + 1` items.

**Result:** `0, 1, ..., n / 2`, each divided by `n × spacing`. For `n = 4` and `spacing = 0.5` it is `[0, 0.5, 1]`.

### fftshift

**In plain words:** Moves the zero frequency to the middle of the chosen axes, in place. Use it to draw a spectrum with the lowest frequency in the centre.

**Inputs:** `x`: the items in C order (any type). `shape`: the length of each axis. `axes`: the axes to shift.

**Result:** `x` changed in place. For `[0, 1, 2, 3, -4, -3, -2, -1]`, one axis of length 8, the result is `[-4, -3, -2, -1, 0, 1, 2, 3]`.

### ifftshift

**In plain words:** Undoes fftshift: it moves the zero frequency back to the first item of each chosen axis, in place.

**Inputs:** The same as fftshift.

**Result:** `x` changed in place. For `[-2, -1, 0, 1, 2]` the result is `[0, 1, 2, -2, -1]`.

### transform_axes_scratch_len

**In plain words:** Tells how long the `scratch` slice must be for transform_axes and transform_axes_u.

**Inputs:** `shape`: the length of each axis. `kinds`: the `AxisKind` of each axis.

**Result:** Four lines and the work of one line, for the axis that needs the most. An axis with `None` needs nothing. A `kinds` list of the wrong length counts the axes that it has. The value saturates at `usize::MAX`. For `shape = [3, 4]` with `[None, Fourier(Forward)]` the result is at least 16.

### transform_axes

**In plain words:** Applies a different transform on each axis of an array: a Fourier transform on one axis, a cosine transform on another, none on a third.

**Inputs:** `x`: complex items in C order. `shape`: the length of each axis. `kinds`: one `AxisKind` for each axis. `norm`: `Backward`, `Ortho` or `Forward`. `out`: a slice with the items of the shape. `scratch`: at least transform_axes_scratch_len`(shape, kinds)` items.

**Result:** An array of the same shape. For a `2 × 2` array `[1, 2, 3, 4]` with `[Fourier(Forward), Real(Dct2)]` and `Backward`, `out[0]` is 20.

### transform_axes_u

**In plain words:** Does the work of transform_axes and also gives the variance of each result. Use it when the array has measurement errors.

**Inputs:** `x`, `shape`, `kinds`, `norm`, `out` and `scratch` as for transform_axes. `std_dev`: one `Complex` for each sample, or one for all. `variance`: a slice of `ComplexVariance` with the items of the shape.

**Result:** `out` has the same bits as the result of transform_axes. `variance` is exact. For the `2 × 2` array of `1, 2, 3, 4` with `[Fourier(Forward), None]`, `std_dev` of 1 and `Backward`, `variance[0].re` is 2.

### fft_batch_scratch_len

**In plain words:** Tells how long the `scratch` slice must be for fft_batch and fft_batch_u.

**Inputs:** `offsets`: the row boundaries, as for fft_batch.

**Result:** The scratch of the longest row. For `offsets = [0, 2, 7]` it equals fft_scratch_len`(5)`. It saturates at `usize::MAX`; a falling list counts the rows that it has.

### fft_batch

**In plain words:** Transforms many rows of unequal length in one call. Each row gets its own Fourier transform.

**Inputs:** `x`: all the rows, one after the other. `offsets`: row `i` is `x[offsets[i]..offsets[i + 1]]`. The offsets start at 0, do not fall, and end at the length of `x`. `direction`, `norm`: as for fft. `out`: a slice with the length of `x`. `scratch`: at least fft_batch_scratch_len`(offsets)` items.

**Result:** `out` holds the transform of each row in the place of that row. An empty row gives an empty row. For `x = [1, 2, 3]` and `offsets = [0, 2, 2, 3]`, the results are `[3, -1]`, an empty row and `[3]`.

### fft_batch_u

**In plain words:** Does the work of fft_batch and also gives the variance of each result. Use it when the samples have measurement errors.

**Inputs:** `x`, `offsets`, `direction`, `norm`, `out` and `scratch` as for fft_batch. `std_dev`: one `Complex` for each sample, or one for all. `variance`: a slice of `ComplexVariance` with the length of `x`.

**Result:** `out` has the same bits as fft_batch. Each row has the result of fft_u on that row alone. For `x = [1, 2]`, `offsets = [0, 2]` and `std_dev` of 1, `variance[0].re` is 2.

### rfftn_scratch_len

**In plain words:** Tells how long the `scratch` slice must be for rfftn and rfftn_u.

**Inputs:** `shape`, `ndim`, `axes`, `axes_len`.

**Result:** The number of complex items of scratch. It equals fftn_scratch_len for the same shape and axes.

**It fails when:** never; it has no error.

### irfftn_scratch_len

**In plain words:** Tells how long the `scratch` slice must be for irfftn and irfftn_u.

**Inputs:** `shape`, `ndim`, `axes`, `axes_len`.

**Result:** The number of complex items of scratch.

**It fails when:** never; it has no error.

### rfftn

**In plain words:** Transforms a real array along chosen axes. The last of `axes` keeps `n / 2 + 1` bins.

**Inputs:** `x`: real items in C order. `shape`, `axes`, `norm`. `out`: complex items of the half spectrum. `scratch`: at least rfftn_scratch_len items.

**Result:** The values of fftn on the same data, for the bins up to `n / 2` on the real axis. For `[1, 2, 3, 4]` with shape `[2, 2]`, axes `[0, 1]` and `Backward`, `out` is `10, -2, -4, 0`.

**It fails when:** the input is empty or not finite, or a length does not fit. The status is not zero and the detail names the argument.

### rfftn_u

**In plain words:** Does the work of rfftn and also gives the variance of each result.

**Inputs:** As for rfftn, with `std_dev`: one real value for each sample, or one for all. `variance`: one record for each output.

**Result:** `out` has the same bits as rfftn. `variance` is exact.

**It fails when:** the input is empty or not finite, or a length does not fit. The status is not zero and the detail names the argument.

### irfftn

**In plain words:** Undoes rfftn. `shape` is the shape of the real result.

**Inputs:** `x`: the half spectrum. `shape`, `axes`, `norm`. `out`: real items of the shape. `scratch`: at least irfftn_scratch_len items.

**Result:** The real values. For the result of the rfftn example, `out` is `1, 2, 3, 4`.

**It fails when:** the input is empty or not finite, or a length does not fit. The status is not zero and the detail names the argument.

### irfftn_u

**In plain words:** Does the work of irfftn and also gives the standard uncertainty of each result.

**Inputs:** As for irfftn, with `std_dev`: one complex value for each input, or one for all. `out_std_dev`: real items of the shape.

**Result:** `out` has the same bits as irfftn.

**It fails when:** the input is empty or not finite, or a length does not fit. The status is not zero and the detail names the argument.

### hartley

**In plain words:** Computes the Hartley transform of real samples: the sum of `x[j]` times cos plus sin of `2 pi j k / n`.

**Inputs:** `x`: real samples. `norm`. `out`: the length of `x`.

**Result:** Real values. For `[1, 0, 0, 0]` with `Backward`, `out` is `1, 1, 1, 1`.

**It fails when:** the input is empty or not finite, or a length does not fit. The status is not zero and the detail names the argument.

### inverse_hartley

**In plain words:** Undoes hartley for the same `norm`.

**Inputs:** `x`, `norm`, `out` as for hartley.

**Result:** The samples.

**It fails when:** the input is empty or not finite, or a length does not fit. The status is not zero and the detail names the argument.

### hartley_u

**In plain words:** Does the work of hartley and also gives the standard uncertainty of each result.

**Inputs:** As for hartley, with `std_dev`: one real value for each sample, or one for all. `out_std_dev`: the length of `x`.

**Result:** `out` has the same bits as hartley. For `[1, 0, 0, 0]` and `std_dev` of 1, each `out_std_dev` is 2.

**It fails when:** the input is empty or not finite, or a length does not fit. The status is not zero and the detail names the argument.

### mdct

**In plain words:** Computes the modified cosine transform: `2n` samples give `n` values.

**Inputs:** `x`: `2n` samples. `window`: `2n` values. `out`: `n` values.

**Result:** The MDCT of the windowed samples.

**It fails when:** the input is empty or not finite, or a length does not fit. The status is not zero and the detail names the argument.

### imdct

**In plain words:** Undoes mdct up to aliasing: `n` values give `2n` windowed samples. Blocks that overlap by `n` add to the signal for a window that obeys the Princen-Bradley rule.

**Inputs:** `x`: `n` values. `window`: `2n` values. `out`: `2n` values.

**Result:** The windowed samples.

**It fails when:** the input is empty or not finite, or a length does not fit. The status is not zero and the detail names the argument.

### walsh_hadamard

**In plain words:** Computes the Walsh-Hadamard transform: sums and differences of the samples.

**Inputs:** `x`: real samples, with a length that is a power of two. `order`: `rm-walsh-natural` or `rm-walsh-sequency`. `norm`. `out`: the length of `x`.

**Result:** Real values. For `[1, 1, 1, 1]` in natural order with `Backward`, `out` is `4, 0, 0, 0`.

**It fails when:** the input is empty or not finite, or a length does not fit. The status is not zero and the detail names the argument.

### inverse_walsh_hadamard

**In plain words:** Undoes walsh_hadamard for the same `order` and `norm`.

**Inputs:** `x`, `order`, `norm`, `out` as for walsh_hadamard.

**Result:** The samples.

**It fails when:** the input is empty or not finite, or a length does not fit. The status is not zero and the detail names the argument.

## Callback support

The current C header has no callback argument.
There is no C function here to receive a `PROCEDURE-POINTER`.
No callback program or `SET ... TO ENTRY` call is needed.

## Release notes

The first COBOL binding has copybooks, direct C calls, both float widths,
and the `_u` forms. The two polar calls need a C adapter.

[Source folder](https://github.com/ricemath/ricemath-spectral-core/tree/main/cobol)

Licence: MIT OR Apache-2.0. See the source repository for licence text.

## Technical notes

### Tests

Build the C library, then run `bash cobol/test.sh`.
The tests replay repository fixtures and compare other calls with the C result.
They check error statuses and continue after rejected input.
Run `bash tools/gate.sh` for the full check.
The gate requires GnuCOBOL 3 or later. It does not install tools.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
