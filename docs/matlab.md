# MATLAB and Octave functions of ricemath-spectral-core

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-core/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-core/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-core/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-core/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-core/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-core/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-spectral-core/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-core/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-core/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/under-construction.md#vb)


This library finds the frequencies that are hidden in a list of numbers, for example the tones in a recording or the repeat pattern in a measurement. It does this for lists of any length, and it can also tell you how sure you can be of each result. The functions in this document call the C library. They do no numeric work in MATLAB code.

## Install

The package is not published. Build it from the repository.

**Build with Octave.** These commands are the commands of `tools/gate.sh`:

```sh
cargo build --release -p ricemath-spectral-core-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_spectral_core_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_spectralcore_mex.mex
```

Then add the folders to the path in Octave:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

To install an Octave package, run `build_pkg` and then `pkg install`. `build_pkg` writes the file `ricemath-spectralcore-<version>.tar.gz` in the folder that you give. It does not write into the repository.

```matlab
addpath('matlab/pkg');
tarball = build_pkg(tempname(), 'target/matlab/ricemath_spectralcore_mex.mex');
pkg('install', tarball);
pkg('load', 'ricemath-spectralcore');
```

**Build with MATLAB.** Use the `mex` command with the same source files and the library `target/release/libricemath_spectral_core_capi.a`:

```matlab
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_spectral_core_capi.a -output ricemath_spectralcore_mex
```

The gate does not run this step, because it has no MATLAB licence. The `checkcode` check is a step for the owner.

## Quick start

The script `matlab/examples/example.m` makes four calls and one error. The error uses the two-output form: the call does not throw, and `err` holds the status, the kind name and the detail of the C library.

```matlab
% Example of ricemath.spectralcore: four calls and one error. Copyright (c) 2026 Kevin J. Rice
x = [1; 2; 3; 4];
spectrum = ricemath.spectralcore.fft(x, 0, 0);
fprintf('fft real: ');
fprintf('%.12g ', real(spectrum));
fprintf('\nfft imag: ');
fprintf('%.12g ', imag(spectrum));
fprintf('\nnext_fast_len(13): %.12g\n', ricemath.spectralcore.next_fast_len(13));
fprintf('fftfreq: ');
fprintf('%.12g ', ricemath.spectralcore.fftfreq(0.5, 4));
variance = struct('re', 0.01, 'im', 0.04, 'covariance', 0.005);
p = ricemath.spectralcore.polar(3 + 4i, variance);
fprintf('\npolar amplitude: %.12g, phase: %.12g\n', p.amplitude, p.phase);
[result, err] = ricemath_spectralcore_call('fft', 'out:c', 'Cii', x, 0, 9);
fprintf('error: status %d, %s, argument %s\n', err.status, err.kind_name, err.argument);
fprintf('result is empty: %d\n', isempty(result));
```

The output is:

<!-- expected output of matlab/examples/example.m -->

```text
fft real: 10 -2 -2 -2 
fft imag: 0 2 0 -2 
next_fast_len(13): 15
fftfreq: 0 0.5 -1 -0.5 
polar amplitude: 5, phase: 0.927295218002
error: status 1, invalid_input, argument norm
result is empty: 1
```

## Functions

All functions are in the package `ricemath.spectralcore`. Call them as `ricemath.spectralcore.<name>(...)`. `ricemath.spectralcore.version()` gives the version text, the version of `Cargo.toml`.

| Function | C export | MATLAB call |
| --- | --- | --- |
| [`dft_direct`](#dft_direct) | `rm_spectralcore_dft_direct` | `ricemath.spectralcore.dft_direct(x, direction, norm)` |
| [`dft_direct_u`](#dft_direct_u) | `rm_spectralcore_dft_direct_u` | `ricemath.spectralcore.dft_direct_u(x, std_dev, direction, norm)` |
| [`fft`](#fft) | `rm_spectralcore_fft` | `ricemath.spectralcore.fft(x, direction, norm)` |
| [`fft_batch`](#fft_batch) | `rm_spectralcore_fft_batch` | `ricemath.spectralcore.fft_batch(x, offsets, direction, norm)` |
| [`fft_batch_scratch_len`](#fft_batch_scratch_len) | `rm_spectralcore_fft_batch_scratch_len` | `ricemath.spectralcore.fft_batch_scratch_len(offsets)` |
| [`fft_batch_u`](#fft_batch_u) | `rm_spectralcore_fft_batch_u` | `ricemath.spectralcore.fft_batch_u(x, std_dev, offsets, direction, norm)` |
| [`fft_scratch_len`](#fft_scratch_len) | `rm_spectralcore_fft_scratch_len` | `ricemath.spectralcore.fft_scratch_len(n)` |
| [`fft_u`](#fft_u) | `rm_spectralcore_fft_u` | `ricemath.spectralcore.fft_u(x, std_dev, direction, norm)` |
| [`fftfreq`](#fftfreq) | `rm_spectralcore_fftfreq` | `ricemath.spectralcore.fftfreq(spacing, out_len)` |
| [`fftn`](#fftn) | `rm_spectralcore_fftn` | `ricemath.spectralcore.fftn(x, shape, axes, direction, norm)` |
| [`fftn_scratch_len`](#fftn_scratch_len) | `rm_spectralcore_fftn_scratch_len` | `ricemath.spectralcore.fftn_scratch_len(shape, axes)` |
| [`fftn_u`](#fftn_u) | `rm_spectralcore_fftn_u` | `ricemath.spectralcore.fftn_u(x, std_dev, shape, axes, direction, norm)` |
| [`fftshift`](#fftshift) | `rm_spectralcore_fftshift` | `ricemath.spectralcore.fftshift(x, shape, axes)` |
| [`hartley`](#hartley) | `rm_spectralcore_hartley` | `ricemath.spectralcore.hartley(x, norm)` |
| [`hartley_u`](#hartley_u) | `rm_spectralcore_hartley_u` | `ricemath.spectralcore.hartley_u(x, std_dev, norm)` |
| [`ifftshift`](#ifftshift) | `rm_spectralcore_ifftshift` | `ricemath.spectralcore.ifftshift(x, shape, axes)` |
| [`imdct`](#imdct) | `rm_spectralcore_imdct` | `ricemath.spectralcore.imdct(x, window)` |
| [`inverse_hartley`](#inverse_hartley) | `rm_spectralcore_inverse_hartley` | `ricemath.spectralcore.inverse_hartley(x, norm)` |
| [`inverse_real_transform`](#inverse_real_transform) | `rm_spectralcore_inverse_real_transform` | `ricemath.spectralcore.inverse_real_transform(x, kind, norm)` |
| [`inverse_walsh_hadamard`](#inverse_walsh_hadamard) | `rm_spectralcore_inverse_walsh_hadamard` | `ricemath.spectralcore.inverse_walsh_hadamard(x, order, norm)` |
| [`irfft`](#irfft) | `rm_spectralcore_irfft` | `ricemath.spectralcore.irfft(x, norm, out_len)` |
| [`irfft_u`](#irfft_u) | `rm_spectralcore_irfft_u` | `ricemath.spectralcore.irfft_u(x, std_dev, norm, out_len)` |
| [`irfftn`](#irfftn) | `rm_spectralcore_irfftn` | `ricemath.spectralcore.irfftn(x, shape, axes, norm)` |
| [`irfftn_scratch_len`](#irfftn_scratch_len) | `rm_spectralcore_irfftn_scratch_len` | `ricemath.spectralcore.irfftn_scratch_len(shape, axes)` |
| [`irfftn_u`](#irfftn_u) | `rm_spectralcore_irfftn_u` | `ricemath.spectralcore.irfftn_u(x, std_dev, shape, axes, norm)` |
| [`mdct`](#mdct) | `rm_spectralcore_mdct` | `ricemath.spectralcore.mdct(x, window)` |
| [`next_fast_len`](#next_fast_len) | `rm_spectralcore_next_fast_len` | `ricemath.spectralcore.next_fast_len(n)` |
| [`polar`](#polar) | `rm_spectralcore_polar` | `ricemath.spectralcore.polar(value, variance)` |
| [`real_scratch_len`](#real_scratch_len) | `rm_spectralcore_real_scratch_len` | `ricemath.spectralcore.real_scratch_len(n, kind)` |
| [`real_transform`](#real_transform) | `rm_spectralcore_real_transform` | `ricemath.spectralcore.real_transform(x, kind, norm)` |
| [`real_transform_u`](#real_transform_u) | `rm_spectralcore_real_transform_u` | `ricemath.spectralcore.real_transform_u(x, std_dev, kind, norm)` |
| [`rfft`](#rfft) | `rm_spectralcore_rfft` | `ricemath.spectralcore.rfft(x, norm)` |
| [`rfft_u`](#rfft_u) | `rm_spectralcore_rfft_u` | `ricemath.spectralcore.rfft_u(x, std_dev, norm)` |
| [`rfftfreq`](#rfftfreq) | `rm_spectralcore_rfftfreq` | `ricemath.spectralcore.rfftfreq(n, spacing)` |
| [`rfftn`](#rfftn) | `rm_spectralcore_rfftn` | `ricemath.spectralcore.rfftn(x, shape, axes, norm)` |
| [`rfftn_scratch_len`](#rfftn_scratch_len) | `rm_spectralcore_rfftn_scratch_len` | `ricemath.spectralcore.rfftn_scratch_len(shape, axes)` |
| [`rfftn_u`](#rfftn_u) | `rm_spectralcore_rfftn_u` | `ricemath.spectralcore.rfftn_u(x, std_dev, shape, axes, norm)` |
| [`transform_axes`](#transform_axes) | `rm_spectralcore_transform_axes` | `ricemath.spectralcore.transform_axes(x, shape, kinds, norm)` |
| [`transform_axes_scratch_len`](#transform_axes_scratch_len) | `rm_spectralcore_transform_axes_scratch_len` | `ricemath.spectralcore.transform_axes_scratch_len(shape, kinds)` |
| [`transform_axes_u`](#transform_axes_u) | `rm_spectralcore_transform_axes_u` | `ricemath.spectralcore.transform_axes_u(x, std_dev, shape, kinds, norm)` |
| [`walsh_hadamard`](#walsh_hadamard) | `rm_spectralcore_walsh_hadamard` | `ricemath.spectralcore.walsh_hadamard(x, order, norm)` |

### Functions with no MATLAB call

### `dft_direct`

**In plain words:** Finds the frequencies in a list of complex samples by the plain definition. Use it for short lists, or to check a fast method.

**Call:** `ricemath.spectralcore.dft_direct(x, direction, norm)` (C export `rm_spectralcore_dft_direct`; a single input calls `rm_spectralcore_dft_direct_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | complex vector | none | samples: a vector (complex or real as the function needs; an empty vector is allowed) | Finite values; the C library checks them. |
| `direction` | integer code | none | 0 forward, 1 inverse | As in the meaning: 0 forward, 1 inverse. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | As in the meaning: 0 backward, 1 ortho, 2 forward. |

**Result:** out: column vector (complex when the result is complex).. In the C core: `out[k]` is the scaled sum of `x[n]` times `e^(-+2 pi i n k / N)` for each `k`. `out` holds `N` complex bins.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | `x` is empty or has more than 2^32 - 1 items, `out` has another length than `x`, or `x` is not finite. `out` is then unchanged. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.dft_direct([1; 2; 3; 4], 0, 0);
disp(out.')
```

```text
 Columns 1 through 3:

   10.0000 +       0i   -2.0000 +  2.0000i   -2.0000 -  0.0000i

 Column 4:

   -2.0000 -  2.0000i
```

**Method:** The defining sum, with `N × N` work.

### `dft_direct_u`

**In plain words:** Does the work of dft_direct and also gives the uncertainty of each result. Use it when the samples have measurement errors.

**Call:** `ricemath.spectralcore.dft_direct_u(x, std_dev, direction, norm)` (C export `rm_spectralcore_dft_direct_u`; a single input calls `rm_spectralcore_dft_direct_u_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | complex vector | none | samples: a vector (complex or real as the function needs; an empty vector is allowed) | Finite values; the C library checks them. |
| `std_dev` | complex vector | none | standard uncertainty: one value, or one for each sample | Finite values; the C library checks them. |
| `direction` | integer code | none | 0 forward, 1 inverse | As in the meaning: 0 forward, 1 inverse. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | As in the meaning: 0 backward, 1 ortho, 2 forward. |

**Result:** out: struct with the C names of the results, with these fields; `out`: column vector, or struct re, im, covariance; `variance`: column vector, or struct re, im, covariance. In the C core: `out` has the same bits as the result of dft_direct. `variance[k]` holds the variance of the real part, the variance of the imaginary part and their covariance for bin `k`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | dft_direct fails, `std_dev` has a wrong length or a value that is negative or not finite, or `variance` has a wrong length. The outputs are then unchanged. | Change the input that the message names. |

**Example:**

```matlab
r = ricemath.spectralcore.dft_direct_u([1; 2; 3; 4], 0.1, 0, 0);
disp(r.out.')
```

```text
 Columns 1 through 3:

   10.0000 +       0i   -2.0000 +  2.0000i   -2.0000 -  0.0000i

 Column 4:

   -2.0000 -  2.0000i
```

**Method:** The sum of the squared kernel times the variances, direct, because the errors of two samples are independent.

### `fft`

**In plain words:** Finds which frequencies a list of complex samples contains, for a list of any length. This is the main Fourier transform of the library.

**Call:** `ricemath.spectralcore.fft(x, direction, norm)` (C export `rm_spectralcore_fft`; a single input calls `rm_spectralcore_fft_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | complex vector | none | samples: a vector (complex or real as the function needs; an empty vector is allowed) | Finite values; the C library checks them. |
| `direction` | integer code | none | 0 forward, 1 inverse | As in the meaning: 0 forward, 1 inverse. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | As in the meaning: 0 backward, 1 ortho, 2 forward. |

**Result:** out: column vector (complex when the result is complex).. In the C core: `out[k]` is the scaled sum of `x[j]` times `e^(-+2 pi i j k / N)`. For `[1, 2, 4]` with `Forward` and `Backward`, `out[0]` is 7.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | `x` is empty or has more than 2^32 - 1 items, `out` has another length than `x`, `scratch` is too short (`Length`), or a value of `x` is not finite (`InvalidInput` naming `x`). `out` is then unchanged. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.fft([1; 2; 3; 4], 0, 0);
disp(out.')
```

```text
   10 +  0i   -2 +  2i   -2 +  0i   -2 -  2i
```

**Method:** Radix steps for lengths with the factors 2, 3 and 5, and Bluestein's method for other lengths.

### `fft_batch`

**In plain words:** See the function list.

**Call:** `ricemath.spectralcore.fft_batch(x, offsets, direction, norm)` (C export `rm_spectralcore_fft_batch`; a single input calls `rm_spectralcore_fft_batch_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | complex vector | none | samples: a vector (complex or real as the function needs; an empty vector is allowed) | Finite values; the C library checks them. |
| `offsets` | vector of counts or indices | zero based | vector of row starts, one more than the number of rows | As in the meaning: zero based. |
| `direction` | integer code | none | 0 forward, 1 inverse | As in the meaning: 0 forward, 1 inverse. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | As in the meaning: 0 backward, 1 ortho, 2 forward. |

**Result:** out: column vector (complex when the result is complex).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | An argument is not valid. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.fft_batch([1; 2; 3; 4], [0; 2; 4], 0, 0);
disp(out.')
```

```text
   3  -1   7  -1
```

**Method:** The C library does the work.

### `fft_batch_scratch_len`

**In plain words:** See the function list.

**Call:** `ricemath.spectralcore.fft_batch_scratch_len(offsets)` (C export `rm_spectralcore_fft_batch_scratch_len`; a single input calls `rm_spectralcore_fft_batch_scratch_len_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `offsets` | vector of counts or indices | zero based | vector of row starts, one more than the number of rows | As in the meaning: zero based. |

**Result:** out: column vector (complex when the result is complex).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | An argument is not valid. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.fft_batch_scratch_len([0; 2; 4]);
disp(out)
```

```text
4
```

**Method:** The C library does the work.

### `fft_batch_u`

**In plain words:** See the function list.

**Call:** `ricemath.spectralcore.fft_batch_u(x, std_dev, offsets, direction, norm)` (C export `rm_spectralcore_fft_batch_u`; a single input calls `rm_spectralcore_fft_batch_u_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | complex vector | none | samples: a vector (complex or real as the function needs; an empty vector is allowed) | Finite values; the C library checks them. |
| `std_dev` | complex vector | none | standard uncertainty: one value, or one for each sample | Finite values; the C library checks them. |
| `offsets` | vector of counts or indices | zero based | vector of row starts, one more than the number of rows | As in the meaning: zero based. |
| `direction` | integer code | none | 0 forward, 1 inverse | As in the meaning: 0 forward, 1 inverse. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | As in the meaning: 0 backward, 1 ortho, 2 forward. |

**Result:** out: struct with the C names of the results, with these fields; `out`: column vector, or struct re, im, covariance; `variance`: column vector, or struct re, im, covariance

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | An argument is not valid. | Change the input that the message names. |

**Example:**

```matlab
r = ricemath.spectralcore.fft_batch_u([1; 2; 3; 4], 0.1, [0; 2; 4], 0, 0);
disp(r.out.')
```

```text
   3  -1   7  -1
```

**Method:** The C library does the work.

### `fft_scratch_len`

**In plain words:** Tells how long the `scratch` slice must be for fft, rfft, irfft and their `_u` forms.

**Call:** `ricemath.spectralcore.fft_scratch_len(n)` (C export `rm_spectralcore_fft_scratch_len`; a single input calls `rm_spectralcore_fft_scratch_len_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | real array | count | transform length | Finite values; the C library checks them. |

**Result:** out: number of scratch items (count), with the shape of the input.. In the C core: `n` items for the result, plus `n` items for a table of roots when `n` has only the factors 2, 3 and 5. Other lengths use the work of Bluestein's method instead. For 8 the result is 16; for 7 it is more than 7. The value saturates at `usize::MAX` when it does not fit.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | It never fails. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.fft_scratch_len(12);
disp(out)
```

```text
24
```

**Method:** A count from the length and its factors.

### `fft_u`

**In plain words:** Does the work of fft and also gives the variance of each result. Use it when the samples have measurement errors.

**Call:** `ricemath.spectralcore.fft_u(x, std_dev, direction, norm)` (C export `rm_spectralcore_fft_u`; a single input calls `rm_spectralcore_fft_u_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | complex vector | none | samples: a vector (complex or real as the function needs; an empty vector is allowed) | Finite values; the C library checks them. |
| `std_dev` | complex vector | none | standard uncertainty: one value, or one for each sample | Finite values; the C library checks them. |
| `direction` | integer code | none | 0 forward, 1 inverse | As in the meaning: 0 forward, 1 inverse. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | As in the meaning: 0 backward, 1 ortho, 2 forward. |

**Result:** out: struct with the C names of the results, with these fields; `out`: column vector, or struct re, im, covariance; `variance`: column vector, or struct re, im, covariance. In the C core: `out` has the same bits as the result of fft. `variance[k]` is exact. For `x = [1, 2]` with `std_dev = [3, 4]` and `Backward`, `variance[0].re` is 25.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | fft fails, `std_dev` or `variance` has a wrong length, or a value of `std_dev` is negative or not finite. The outputs are then unchanged. | Change the input that the message names. |

**Example:**

```matlab
r = ricemath.spectralcore.fft_u([1; 2; 3; 4], 0.1, 0, 0);
disp(r.out.')
```

```text
   10 +  0i   -2 +  2i   -2 +  0i   -2 -  2i
```

**Method:** One more transform: the squares of the kernel are a kernel at twice the frequency.

### `fftfreq`

**In plain words:** Lists the frequency of each bin of fft, so that you can label a spectrum.

**Call:** `ricemath.spectralcore.fftfreq(spacing, out_len)` (C export `rm_spectralcore_fftfreq`; a single input calls `rm_spectralcore_fftfreq_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `spacing` | real scalar | none | sample spacing | Finite values; the C library checks them. |
| `out_len` | count | count | number of items of the result | Finite values; the C library checks them. |

**Result:** out: column vector (complex when the result is complex).. In the C core: `out` holds `0, 1, ..., (n - 1) / 2, -(n / 2), ..., -1`, each divided by `n × spacing`: cycles for each unit of spacing, in the order of NumPy `fftfreq`. For `spacing = 1` and 5 items it is `[0, 0.2, 0.4, -0.4, -0.2]`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | `out` is empty or has more than 2^32 - 1 items (`Length` naming `out`), or `spacing` is 0 or not finite (`InvalidInput` naming `spacing`). `out` is then unchanged. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.fftfreq(0.5, 4);
disp(out.')
```

```text
        0   0.5000  -1.0000  -0.5000
```

**Method:** The list of the bin numbers, divided by `n × spacing`.

### `fftn`

**In plain words:** Finds the frequencies along the axes that you choose of an array with several axes, such as an image or a data cube.

**Call:** `ricemath.spectralcore.fftn(x, shape, axes, direction, norm)` (C export `rm_spectralcore_fftn`; a single input calls `rm_spectralcore_fftn_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | complex vector | none | samples: a vector (complex or real as the function needs; an empty vector is allowed) | Finite values; the C library checks them. |
| `shape` | vector of counts or indices | C order | vector of the lengths of the axes | Finite values; the C library checks them. |
| `axes` | vector of counts or indices | none | vector of the axes to transform (zero based, as in the C library) | As in the meaning: zero based. |
| `direction` | integer code | none | 0 forward, 1 inverse | As in the meaning: 0 forward, 1 inverse. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | As in the meaning: 0 backward, 1 ortho, 2 forward. |

**Result:** out: column vector (complex when the result is complex).. In the C core: An array of the same shape. With no axes the result is a copy of `x`. For a `2 × 2` array `[1, 2, 3, 4]`, both axes, `Forward` and `Backward`, `out[0]` is 10 and `out[3]` is 0.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | a length of `shape` is 0 or above 2^32 - 1, or an axis is two times in `axes` or not in the shape (`InvalidInput`); the shape has too many items (`Overflow`); `x` or `out` does not have the items of the shape, or `scratch` is too short (`Length`); a value of `x` is not finite. These errors leave `out` unchanged. A value that grows beyond the float range during the work gives an error that names `x`; `out` then holds part of the work. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.fftn([1; 2; 3; 4], [2; 2], [0; 1], 0, 0);
disp(out.')
```

```text
   10   -2   -4    0
```

**Method:** The one-axis fft on each line along each axis.

### `fftn_scratch_len`

**In plain words:** Tells how long the `scratch` slice must be for fftn and fftn_u.

**Call:** `ricemath.spectralcore.fftn_scratch_len(shape, axes)` (C export `rm_spectralcore_fftn_scratch_len`; a single input calls `rm_spectralcore_fftn_scratch_len_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `shape` | vector of counts or indices | C order | vector of the lengths of the axes | Finite values; the C library checks them. |
| `axes` | vector of counts or indices | none | vector of the axes to transform (zero based, as in the C library) | As in the meaning: zero based. |

**Result:** out: column vector (complex when the result is complex).. In the C core: Two lines and the scratch of one line, for the longest of the `axes`. An axis that is not in `shape` counts as 0. For `shape = [3, 4]` and `axes = [0, 1]` the result is `8 + fft_scratch_len(4)`. It saturates at `usize::MAX` when it does not fit.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | It never fails. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.fftn_scratch_len([2; 2], [0; 1]);
disp(out)
```

```text
8
```

**Method:** A count from the longest axis.

### `fftn_u`

**In plain words:** Does the work of fftn and also gives the variance of each result. Use it when the array has measurement errors.

**Call:** `ricemath.spectralcore.fftn_u(x, std_dev, shape, axes, direction, norm)` (C export `rm_spectralcore_fftn_u`; a single input calls `rm_spectralcore_fftn_u_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | complex vector | none | samples: a vector (complex or real as the function needs; an empty vector is allowed) | Finite values; the C library checks them. |
| `std_dev` | complex vector | none | standard uncertainty: one value, or one for each sample | Finite values; the C library checks them. |
| `shape` | vector of counts or indices | C order | vector of the lengths of the axes | Finite values; the C library checks them. |
| `axes` | vector of counts or indices | none | vector of the axes to transform (zero based, as in the C library) | As in the meaning: zero based. |
| `direction` | integer code | none | 0 forward, 1 inverse | As in the meaning: 0 forward, 1 inverse. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | As in the meaning: 0 backward, 1 ortho, 2 forward. |

**Result:** out: struct with the C names of the results, with these fields; `out`: column vector, or struct re, im, covariance; `variance`: column vector, or struct re, im, covariance. In the C core: `out` has the same bits as the result of fftn. `variance` is exact. For a `2 × 2` array of `1, 2, 3, 4` with `std_dev` of 1 and both axes, `variance[0].re` is 4.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | fftn fails, or `std_dev` or `variance` has a wrong length or a value that is negative or not finite. The outputs are then unchanged. | Change the input that the message names. |

**Example:**

```matlab
r = ricemath.spectralcore.fftn_u([1; 2; 3; 4], 0.1, [2; 2], [0; 1], 0, 0);
disp(r.out.')
```

```text
   10   -2   -4    0
```

**Method:** One more transform of the differences of the two variances of each sample over all axes, read at twice each frequency.

### `fftshift`

**In plain words:** Moves the zero frequency to the middle of the chosen axes, in place. Use it to draw a spectrum with the lowest frequency in the centre.

**Call:** `ricemath.spectralcore.fftshift(x, shape, axes)` (C export `rm_spectralcore_fftshift`; a single input calls `rm_spectralcore_fftshift_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | complex vector | none | samples: a vector (complex or real as the function needs; an empty vector is allowed) | Finite values; the C library checks them. |
| `shape` | vector of counts or indices | C order | vector of the lengths of the axes | Finite values; the C library checks them. |
| `axes` | vector of counts or indices | none | vector of the axes to transform (zero based, as in the C library) | As in the meaning: zero based. |

**Result:** out: column vector (complex when the result is complex).. In the C core: `x` changed in place. For `[0, 1, 2, 3, -4, -3, -2, -1]`, one axis of length 8, the result is `[-4, -3, -2, -1, 0, 1, 2, 3]`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | The shape or axes are wrong, as for fftn, or `x` does not have the items of the shape (`Length` naming `x`). `x` is then unchanged. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.fftshift([1; 2; 3; 4], 4, 0);
disp(out.')
```

```text
   3   4   1   2
```

**Method:** A roll of each line to the right by `n / 2` places, done with three reversals.

### `hartley`

**In plain words:** Computes the Hartley transform of real samples. The result is real and has the same length.

**Call:** `ricemath.spectralcore.hartley(x, norm)` (C export `rm_spectralcore_hartley`; a single input calls `rm_spectralcore_hartley_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | samples: a vector (an empty vector is allowed) | Finite values; the C library checks them. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | As in the meaning: 0 backward, 1 ortho, 2 forward. |

**Result:** out: column vector of real values, as long as `x`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | The input has a bad value or length. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.hartley([1; 2; 3; 4], 0);
```

**Method:** The Hartley transform is the real part minus the imaginary part of the Fourier transform, `H[k] = sum x[n] (cos + sin)(2 pi n k / N)`.

### `hartley_u`

**In plain words:** Computes the Hartley transform and carries the standard uncertainties of the samples to the result.

**Call:** `ricemath.spectralcore.hartley_u(x, std_dev, norm)` (C export `rm_spectralcore_hartley_u`; a single input calls `rm_spectralcore_hartley_u_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | samples: a vector (an empty vector is allowed) | Finite values; the C library checks them. |
| `std_dev` | real vector | as `x` | standard uncertainty: one value, or one for each sample | Finite and not negative. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | As in the meaning: 0 backward, 1 ortho, 2 forward. |

**Result:** out: struct with the fields of the C names: the real values and their standard uncertainties.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | The input has a bad value or length, or `std_dev` has a bad length. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.hartley_u([1; 2; 3; 4], 0.1, 0);
```

**Method:** The transform is linear, so the uncertainties go through the same matrix as the values.

### `ifftshift`

**In plain words:** Undoes fftshift: it moves the zero frequency back to the first item of each chosen axis, in place.

**Call:** `ricemath.spectralcore.ifftshift(x, shape, axes)` (C export `rm_spectralcore_ifftshift`; a single input calls `rm_spectralcore_ifftshift_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | complex vector | none | samples: a vector (complex or real as the function needs; an empty vector is allowed) | Finite values; the C library checks them. |
| `shape` | vector of counts or indices | C order | vector of the lengths of the axes | Finite values; the C library checks them. |
| `axes` | vector of counts or indices | none | vector of the axes to transform (zero based, as in the C library) | As in the meaning: zero based. |

**Result:** out: column vector (complex when the result is complex).. In the C core: `x` changed in place. For `[-2, -1, 0, 1, 2]` the result is `[0, 1, 2, -2, -1]`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | The same as fftshift. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.ifftshift([1; 2; 3; 4], 4, 0);
disp(out.')
```

```text
   3   4   1   2
```

**Method:** A roll of each line to the right by `n - n / 2` places, which is the other direction.

### `imdct`

**In plain words:** Computes the inverse modified discrete cosine transform: it gives a block of 2N windowed samples from N coefficients.

**Call:** `ricemath.spectralcore.imdct(x, window)` (C export `rm_spectralcore_imdct`; a single input calls `rm_spectralcore_imdct_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | N coefficients: a vector (an empty vector is allowed) | Finite values; the C library checks them. |
| `window` | real vector | none | window of 2N weights (a vector as long as the 2N-sample block) | Finite values; the length is 2N. |

**Result:** out: column vector of 2N real values.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | `window` is not 2N long, or a value is not finite. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.imdct([1; 2], ones(4, 1));
```

**Method:** The transform of the block with the window applied; the blocks overlap and add to rebuild a signal.

### `inverse_hartley`

**In plain words:** Undoes hartley: it gives back the samples from the Hartley coefficients. Use the same `norm` as for the forward call.

**Call:** `ricemath.spectralcore.inverse_hartley(x, norm)` (C export `rm_spectralcore_inverse_hartley`; a single input calls `rm_spectralcore_inverse_hartley_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | samples: a vector (an empty vector is allowed) | Finite values; the C library checks them. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | As in the meaning: 0 backward, 1 ortho, 2 forward. |

**Result:** out: column vector of real values, as long as `x`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | The same as hartley. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.inverse_hartley([1; 2; 3; 4], 0);
```

**Method:** The matching transform with the scale exchanged.

### `inverse_real_transform`

**In plain words:** Undoes real_transform: it gives back the samples from the coefficients. Use the same `kind` and `norm` as for the forward call.

**Call:** `ricemath.spectralcore.inverse_real_transform(x, kind, norm)` (C export `rm_spectralcore_inverse_real_transform`; a single input calls `rm_spectralcore_inverse_real_transform_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | samples: a vector (complex or real as the function needs; an empty vector is allowed) | Finite values; the C library checks them. |
| `kind` | integer code | none | code of the real transform 0 to 15: DCT 1 to 4, DST 1 to 4, DCT 5 to 8 (8 to 11), DST 5 to 8 (12 to 15) | As in the meaning: 0 to 15. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | As in the meaning: 0 backward, 1 ortho, 2 forward. |

**Result:** out: column vector (complex when the result is complex).. In the C core: The samples. For `[3, -1]` with `Dct1` and `Backward` the result is `[1, 2]`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | The same as real_transform. `out` is unchanged on input errors. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.inverse_real_transform([1; 2; 3; 4], 0, 0);
disp(out.')
```

```text
   2.5000e+00  -6.6667e-01   2.9606e-16  -1.6667e-01
```

**Method:** The matching transform with the scale exchanged.

### `inverse_walsh_hadamard`

**In plain words:** Undoes walsh_hadamard: it gives back the samples. Use the same `order` and `norm` as for the forward call.

**Call:** `ricemath.spectralcore.inverse_walsh_hadamard(x, order, norm)` (C export `rm_spectralcore_inverse_walsh_hadamard`; a single input calls `rm_spectralcore_inverse_walsh_hadamard_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | samples: a vector (the length is a power of two; an empty vector is allowed) | Finite values; the C library checks them. |
| `order` | integer code | none | code of the Walsh-Hadamard order | A code that the C library knows. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | As in the meaning: 0 backward, 1 ortho, 2 forward. |

**Result:** out: column vector of real values, as long as `x`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | The length is not a power of two, or the order is not known. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.inverse_walsh_hadamard([1; 1], 0, 0);
```

**Method:** The matching transform with the scale exchanged.

### `irfft`

**In plain words:** Goes back from the bins of rfft to the real samples.

**Call:** `ricemath.spectralcore.irfft(x, norm, out_len)` (C export `rm_spectralcore_irfft`; a single input calls `rm_spectralcore_irfft_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | complex vector | none | samples: a vector (complex or real as the function needs; an empty vector is allowed) | Finite values; the C library checks them. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | As in the meaning: 0 backward, 1 ortho, 2 forward. |
| `out_len` | count | count | number of items of the result | Finite values; the C library checks them. |

**Result:** out: column vector (complex when the result is complex).. In the C core: The `N` real samples. For bins `[10, -2 + 2i, -2]`, `Backward` and `N = 4` the result is `[1, 2, 3, 4]`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | `out` is empty or has more than 2^32 - 1 items, `x` does not have `out.len() / 2 + 1` items, `scratch` is too short (`Length`), or a value of `x` is not finite (`InvalidInput` naming `x`). `out` is then unchanged. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.irfft([10; -2 + 2i; -2], 0, 4);
disp(out.')
```

```text
   1   2   3   4
```

**Method:** The inverse transform of the whole spectrum, built from its half by the symmetry of a real signal.

### `irfft_u`

**In plain words:** Does the work of irfft and also gives the standard uncertainty of each sample. Use it when the bins have errors.

**Call:** `ricemath.spectralcore.irfft_u(x, std_dev, norm, out_len)` (C export `rm_spectralcore_irfft_u`; a single input calls `rm_spectralcore_irfft_u_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | complex vector | none | samples: a vector (complex or real as the function needs; an empty vector is allowed) | Finite values; the C library checks them. |
| `std_dev` | complex vector | none | standard uncertainty: one value, or one for each sample | Finite values; the C library checks them. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | As in the meaning: 0 backward, 1 ortho, 2 forward. |
| `out_len` | count | count | number of items of the result | Finite values; the C library checks them. |

**Result:** out: struct with the C names of the results, with these fields; `out`: column vector, or struct re, im, covariance; `out_std_dev`: column vector, or struct re, im, covariance. In the C core: `out` has the same bits as the result of irfft. `out_std_dev` holds the exact standard uncertainty of each sample. For bins `[2, 1]`, `std_dev = [0.5]` and `Forward`, `out[0]` is 3 and `out_std_dev[0]` is the square root of 0.5.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | irfft fails, `std_dev` or `out_std_dev` has a wrong length, or a value of `std_dev` is negative or not finite. The outputs are then unchanged. | Change the input that the message names. |

**Example:**

```matlab
r = ricemath.spectralcore.irfft_u([10; -2 + 2i; -2], 0.1, 0, 4);
disp(r.out.')
```

```text
   1   2   3   4
```

**Method:** The rule of fft_u for the inverse transform of the whole spectrum.

### `irfftn`

**In plain words:** Computes the inverse of rfftn: it turns a half spectrum back into a real array over some axes.

**Call:** `ricemath.spectralcore.irfftn(x, shape, axes, norm)` (C export `rm_spectralcore_irfftn`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | vector | none | half spectrum, items in C order | Finite values; the C library checks them. |
| `shape` | integer vector | none | length of each axis, in C order | Each from 1 to 2^32 - 1; the product is the item count. |
| `axes` | integer vector | none | axes to transform, zero based; the last one is the real axis | At least one, no axis two times. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | 0, 1 or 2. |

**Result:** the real array in C order, one column vector. For the half spectrum of `[1; 2; 3; 4]` it gives back `1, 2, 3, 4`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | The shape, the axes or the length of `x` are not valid. | Change the input that the message names. |

**Example:**

```matlab
h = ricemath.spectralcore.rfftn([1; 2; 3; 4], [2 2], [0 1], 0);
r = ricemath.spectralcore.irfftn(h, [2 2], [0 1], 0);
```

### `irfftn_scratch_len`

**In plain words:** Tells how long the `scratch` slice must be for irfftn.

**Call:** `ricemath.spectralcore.irfftn_scratch_len(shape, axes)` (C export `rm_spectralcore_irfftn_scratch_len`; a single input calls `rm_spectralcore_irfftn_scratch_len_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `shape` | vector of counts or indices | C order | vector of the lengths of the axes | Finite values; the C library checks them. |
| `axes` | vector of counts or indices | none | vector of the axes to transform (zero based, as in the C library) | As in the meaning: zero based. |

**Result:** out: number of complex scratch items (count).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | The shape or the axes are not valid. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.irfftn_scratch_len([4 4], [0 1]);
```

**Method:** The count that the C library needs for the real inverse transform over these axes.

### `irfftn_u`

**In plain words:** Does the work of irfftn and also gives the standard uncertainty of each result.

**Call:** `ricemath.spectralcore.irfftn_u(x, std_dev, shape, axes, norm)` (C export `rm_spectralcore_irfftn_u`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | vector | none | half spectrum, items in C order | Finite values; the C library checks them. |
| `std_dev` | real vector | none | standard uncertainty: one value, or one for each sample | Finite, not negative. |
| `shape` | integer vector | none | length of each axis, in C order | Each from 1 to 2^32 - 1; the product is the item count. |
| `axes` | integer vector | none | axes to transform, zero based; the last one is the real axis | At least one, no axis two times. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | 0, 1 or 2. |

**Result:** struct with `out` as for irfftn and `out_std_dev`, one value for each item of the real array.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | The shape, the axes or the length of `x` are not valid. | Change the input that the message names. |

**Example:**

```matlab
h = ricemath.spectralcore.rfftn([1; 2; 3; 4], [2 2], [0 1], 0);
r = ricemath.spectralcore.irfftn_u(h, 0.1, [2 2], [0 1], 0);
```

### `mdct`

**In plain words:** Computes the modified discrete cosine transform of a block of 2N samples: it gives N coefficients.

**Call:** `ricemath.spectralcore.mdct(x, window)` (C export `rm_spectralcore_mdct`; a single input calls `rm_spectralcore_mdct_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | 2N samples: a vector (an empty vector is allowed) | Finite values; the C library checks them. |
| `window` | real vector | none | window of 2N weights (a vector as long as the 2N-sample block) | Finite values; the length is 2N. |

**Result:** out: column vector of N real values.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | `window` is not 2N long, or a value is not finite. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.mdct([1; 2; 3; 4], ones(4, 1));
```

**Method:** The block is multiplied by the window and folded to N values, then a type 4 cosine transform is applied.

### `next_fast_len`

**In plain words:** Finds the next length, not below `n`, that a fast transform likes best.

**Call:** `ricemath.spectralcore.next_fast_len(n)` (C export `rm_spectralcore_next_fast_len`; a single input calls `rm_spectralcore_next_fast_len_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | real array | count | length | Finite values; the C library checks them. |

**Result:** out: the length (count), with the shape of the input.. In the C core: The smallest product of 2, 3 and 5 that is not below `n`. For 13 it is 15; for 1025 it is 1080.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | `n` is 0 (`InvalidInput` naming `n`), or the result does not fit in `usize` (`Overflow`). | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.next_fast_len(13);
disp(out)
```

```text
15
```

**Method:** A search over the products of powers of 2, 3 and 5.

### `polar`

**In plain words:** Turns a complex result and its variance into an amplitude and a phase, each with an uncertainty. Use it to read a bin as a size and an angle.

**Call:** `ricemath.spectralcore.polar(value, variance)` (C export `rm_spectralcore_polar`; a single input calls `rm_spectralcore_polar_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `value` | array | any unit | complex value | Finite values; the C library checks them. |
| `variance` | array | unit squared | struct with fields re, im, covariance: the variances of the real and imaginary part and their covariance | Finite values; the C library checks them. |

**Result:** out: struct with the C field names, each with the shape of the input; `amplitude`: amplitude (unit of value); `amplitude_std_dev`: standard deviation of the amplitude (unit of value); `phase`: phase (radian); `phase_std_dev`: standard deviation of the phase (radian). In the C core: A `Polar` with `amplitude`, `amplitude_std_dev`, `phase` in radians from `-pi` to `pi`, and `phase_std_dev` in radians. For `3 + 4i` with variances `0.01` and covariance `0`, the amplitude is 5 and its standard uncertainty is 0.1.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | `value` or `variance` is not finite, a variance is negative, or `value` is zero within its uncertainty: its squared amplitude is not above the largest variance in any direction, so the phase has no meaning. The error is `InvalidInput`. | Change the input that the message names. |

**Example:**

```matlab
v = struct('re', 0.01, 'im', 0.04, 'covariance', 0.005);
out = ricemath.spectralcore.polar(3 + 4i, v);
fprintf('%.12g %.12g\n', out.amplitude, out.phase);
```

```text
5 0.927295218002
```

**Method:** The first derivative of amplitude and phase with respect to the two parts.

### `real_scratch_len`

**In plain words:** Tells how long the `scratch` slice must be for the real transform functions.

**Call:** `ricemath.spectralcore.real_scratch_len(n, kind)` (C export `rm_spectralcore_real_scratch_len`; a single input calls `rm_spectralcore_real_scratch_len_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | real array | count | transform length | Finite values; the C library checks them. |
| `kind` | real array | none | kind code 0 to 15: DCT 1 to 4, DST 1 to 4, DCT 5 to 8 (8 to 11), DST 5 to 8 (12 to 15) | As in the meaning: 0 to 15. |

**Result:** out: number of scratch items (count), with the shape of the input.. In the C core: The number of complex items of scratch. For 4 samples of `Dct2` it is 24. The value saturates at `usize::MAX` when it does not fit. A sample count that is not valid is rejected by the transform functions, not by this one.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | It never fails. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.real_scratch_len(8, 1);
disp(out)
```

```text
64
```

**Method:** The scratch holds the input and output of one Fourier transform of length `2*(n-1)` for `Dct1`, `2*(n+1)` for `Dst1` and `2*n` for the other types, plus fft_scratch_len of that length.

### `real_transform`

**In plain words:** Computes a cosine or sine transform of real samples. The result is real.

**Call:** `ricemath.spectralcore.real_transform(x, kind, norm)` (C export `rm_spectralcore_real_transform`; a single input calls `rm_spectralcore_real_transform_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | samples: a vector (complex or real as the function needs; an empty vector is allowed) | Finite values; the C library checks them. |
| `kind` | integer code | none | code of the real transform 0 to 15: DCT 1 to 4, DST 1 to 4, DCT 5 to 8 (8 to 11), DST 5 to 8 (12 to 15) | As in the meaning: 0 to 15. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | As in the meaning: 0 backward, 1 ortho, 2 forward. |

**Result:** out: column vector (complex when the result is complex).. In the C core: The kernel is `2*cos(pi*(j+a)*(k+b)/d)` or `2*sin(...)`. The offsets `(a, b)` are `(0, 0)`, `(1/2, 0)`, `(0, 1/2)`, `(1/2, 1/2)` for cosine types I to IV, and `(1, 1)`, `(1/2, 1)`, `(1, 1/2)`, `(1/2, 1/2)` for sine types I to IV. `d` is `n-1` for `Dct1`, `n+1` for `Dst1` and `n` otherwise. `Backward` has no scale, `Forward` divides by `2*d`, and `Ortho` divides by `sqrt(2*d)` with the endpoint factors that make the matrix orthogonal. For `[1, 2]` with `Dct2` and `Backward`, `out[0]` is 6.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | `x` is empty, `Dct1` has fewer than 2 samples, a value of `x` is not finite, or the Fourier length is above 2^32 - 1 (all name `x`); `out` has another length than `x`; `scratch` is shorter than real_scratch_len; or size arithmetic overflows (`Overflow`). `out` is unchanged on input errors. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.real_transform([1; 2; 3; 4], 0, 0);
disp(out.')
```

```text
   1.5000e+01  -4.0000e+00   1.7764e-15  -1.0000e+00
```

**Method:** One complex Fourier transform with a phase rotation, in `O(n log n)` work.

### `real_transform_u`

**In plain words:** Does the work of real_transform and also gives the standard uncertainty of each coefficient. Use it when the samples have errors.

**Call:** `ricemath.spectralcore.real_transform_u(x, std_dev, kind, norm)` (C export `rm_spectralcore_real_transform_u`; a single input calls `rm_spectralcore_real_transform_u_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | samples: a vector (complex or real as the function needs; an empty vector is allowed) | Finite values; the C library checks them. |
| `std_dev` | real vector | none | standard uncertainty: one value, or one for each sample | Finite values; the C library checks them. |
| `kind` | integer code | none | code of the real transform 0 to 15: DCT 1 to 4, DST 1 to 4, DCT 5 to 8 (8 to 11), DST 5 to 8 (12 to 15) | As in the meaning: 0 to 15. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | As in the meaning: 0 backward, 1 ortho, 2 forward. |

**Result:** out: struct with the C names of the results, with these fields; `out`: column vector, or struct re, im, covariance; `out_std_dev`: column vector, or struct re, im, covariance. In the C core: `out` has the same bits as real_transform. `std_out[k]` is the exact standard uncertainty of `out[k]`. Zero uncertainties give zero. For `[1, 2]` with `std_dev = [0]` and `Dct2` and `Ortho`, `std_out` is `[0, 0]`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | real_transform fails, `std_dev` has an invalid value or length, or `std_out` has another length than `x`. The outputs are unchanged on input errors. | Change the input that the message names. |

**Example:**

```matlab
r = ricemath.spectralcore.real_transform_u([1; 2; 3; 4], 0.1, 0, 0);
disp(r.out.')
```

```text
   1.5000e+01  -4.0000e+00   1.7764e-15  -1.0000e+00
```

**Method:** A Fourier transform of the weighted variances at twice the frequency.

### `rfft`

**In plain words:** Finds the frequencies in a list of real samples, such as sensor readings. It gives only the bins from frequency 0 up, because the other bins mirror them.

**Call:** `ricemath.spectralcore.rfft(x, norm)` (C export `rm_spectralcore_rfft`; a single input calls `rm_spectralcore_rfft_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | samples: a vector (complex or real as the function needs; an empty vector is allowed) | Finite values; the C library checks them. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | As in the meaning: 0 backward, 1 ortho, 2 forward. |

**Result:** out: column vector (complex when the result is complex).. In the C core: The `N / 2 + 1` bins from frequency 0 up. The imaginary part of bin 0, and of bin `N / 2` for an even `N`, is 0. For `[1, 2, 3, 4]` with `Backward`, bin 0 is 10 and bin 2 is -2.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | `x` is empty or has more than 2^32 - 1 items, `out` does not have `x.len() / 2 + 1` items, `scratch` is too short (`Length`), or a value of `x` is not finite (`InvalidInput` naming `x`). `out` is then unchanged. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.rfft([1; 2; 3; 4], 0);
disp(out.')
```

```text
   10 +  0i   -2 +  2i   -2 +  0i
```

**Method:** The Fourier transform of the samples, with the mirror half left out.

### `rfft_u`

**In plain words:** Does the work of rfft and also gives the variance of each bin. Use it when the real samples have measurement errors.

**Call:** `ricemath.spectralcore.rfft_u(x, std_dev, norm)` (C export `rm_spectralcore_rfft_u`; a single input calls `rm_spectralcore_rfft_u_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | samples: a vector (complex or real as the function needs; an empty vector is allowed) | Finite values; the C library checks them. |
| `std_dev` | real vector | none | standard uncertainty: one value, or one for each sample | Finite values; the C library checks them. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | As in the meaning: 0 backward, 1 ortho, 2 forward. |

**Result:** out: struct with the C names of the results, with these fields; `out`: column vector, or struct re, im, covariance; `variance`: column vector, or struct re, im, covariance. In the C core: `out` has the same bits as the result of rfft. `variance` has one item for each bin and is exact. For `x = [1, 2]` and `std_dev = [0.5]`, `variance[0].re` is 0.5.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | rfft fails, `std_dev` or `variance` has a wrong length, or a value of `std_dev` is negative or not finite. The outputs are then unchanged. | Change the input that the message names. |

**Example:**

```matlab
r = ricemath.spectralcore.rfft_u([1; 2; 3; 4], 0.1, 0);
disp(r.out.')
```

```text
   10 +  0i   -2 +  2i   -2 +  0i
```

**Method:** The rule of fft_u on the real samples.

### `rfftfreq`

**In plain words:** Lists the frequency of each bin of rfft, so that you can label a spectrum.

**Call:** `ricemath.spectralcore.rfftfreq(n, spacing)` (C export `rm_spectralcore_rfftfreq`; a single input calls `rm_spectralcore_rfftfreq_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | count | count | transform length | Finite values; the C library checks them. |
| `spacing` | real scalar | none | sample spacing | Finite values; the C library checks them. |

**Result:** out: column vector (complex when the result is complex).. In the C core: `0, 1, ..., n / 2`, each divided by `n × spacing`. For `n = 4` and `spacing = 0.5` it is `[0, 0.5, 1]`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | `n` is 0 or above 2^32 - 1, or `out` does not have `n / 2 + 1` items (`Length`); `spacing` is 0 or not finite (`InvalidInput`). `out` is then unchanged. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.rfftfreq(4, 0.5);
disp(out.')
```

```text
        0   0.5000   1.0000
```

**Method:** The list of the bin numbers, divided by `n × spacing`.

### `rfftn`

**In plain words:** Computes the Fourier transform of a real array over some axes and gives the half spectrum.

**Call:** `ricemath.spectralcore.rfftn(x, shape, axes, norm)` (C export `rm_spectralcore_rfftn`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | vector | none | real items in C order | Finite values; the C library checks them. |
| `shape` | integer vector | none | length of each axis, in C order | Each from 1 to 2^32 - 1; the product is the item count. |
| `axes` | integer vector | none | axes to transform, zero based; the last one is the real axis | At least one, no axis two times. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | 0, 1 or 2. |

**Result:** the half spectrum, one column vector of complex values. For `x = [1; 2; 3; 4]`, `shape = [2 2]` and `axes = [0 1]` the real parts are `10, -2, -4, 0`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | The shape, the axes or the length of `x` are not valid. | Change the input that the message names. |

**Example:**

```matlab
h = ricemath.spectralcore.rfftn([1; 2; 3; 4], [2 2], [0 1], 0);
```

### `rfftn_scratch_len`

**In plain words:** Tells how long the `scratch` slice must be for rfftn.

**Call:** `ricemath.spectralcore.rfftn_scratch_len(shape, axes)` (C export `rm_spectralcore_rfftn_scratch_len`; a single input calls `rm_spectralcore_rfftn_scratch_len_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `shape` | vector of counts or indices | C order | vector of the lengths of the axes | Finite values; the C library checks them. |
| `axes` | vector of counts or indices | none | vector of the axes to transform (zero based, as in the C library) | As in the meaning: zero based. |

**Result:** out: number of complex scratch items (count).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | The shape or the axes are not valid. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.rfftn_scratch_len([4 4], [0 1]);
```

**Method:** The count that the C library needs for the real forward transform over these axes.

### `rfftn_u`

**In plain words:** Does the work of rfftn and also gives the variance of each result.

**Call:** `ricemath.spectralcore.rfftn_u(x, std_dev, shape, axes, norm)` (C export `rm_spectralcore_rfftn_u`).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | vector | none | real items in C order | Finite values; the C library checks them. |
| `std_dev` | real vector | none | standard uncertainty: one value, or one for each sample | Finite, not negative. |
| `shape` | integer vector | none | length of each axis, in C order | Each from 1 to 2^32 - 1; the product is the item count. |
| `axes` | integer vector | none | axes to transform, zero based; the last one is the real axis | At least one, no axis two times. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | 0, 1 or 2. |

**Result:** struct with `out` as for rfftn and `variance`, one value for each item of the half spectrum.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | The shape, the axes or the length of `x` are not valid. | Change the input that the message names. |

**Example:**

```matlab
r = ricemath.spectralcore.rfftn_u([1; 2; 3; 4], 0.1, [2 2], [0 1], 0);
```

### `transform_axes`

**In plain words:** See the function list.

**Call:** `ricemath.spectralcore.transform_axes(x, shape, kinds, norm)` (C export `rm_spectralcore_transform_axes`; a single input calls `rm_spectralcore_transform_axes_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | complex vector | none | samples: a vector (complex or real as the function needs; an empty vector is allowed) | Finite values; the C library checks them. |
| `shape` | vector of counts or indices | C order | vector of the lengths of the axes | Finite values; the C library checks them. |
| `kinds` | vector of integer codes | none | vector with one code for each axis: 0 none, 1 forward, 2 inverse, 3 real | Finite values; the C library checks them. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | As in the meaning: 0 backward, 1 ortho, 2 forward. |

**Result:** out: column vector (complex when the result is complex).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | An argument is not valid. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.transform_axes([1; 2; 3; 4], [2; 2], [1; 1], 0);
disp(out.')
```

```text
   10   -2   -4    0
```

**Method:** The C library does the work.

### `transform_axes_scratch_len`

**In plain words:** See the function list.

**Call:** `ricemath.spectralcore.transform_axes_scratch_len(shape, kinds)` (C export `rm_spectralcore_transform_axes_scratch_len`; a single input calls `rm_spectralcore_transform_axes_scratch_len_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `shape` | vector of counts or indices | C order | vector of the lengths of the axes | Finite values; the C library checks them. |
| `kinds` | vector of integer codes | none | vector with one code for each axis: 0 none, 1 forward, 2 inverse, 3 real | Finite values; the C library checks them. |

**Result:** out: column vector (complex when the result is complex).

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | An argument is not valid. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.transform_axes_scratch_len([2; 2], [1; 1]);
disp(out)
```

```text
12
```

**Method:** The C library does the work.

### `transform_axes_u`

**In plain words:** See the function list.

**Call:** `ricemath.spectralcore.transform_axes_u(x, std_dev, shape, kinds, norm)` (C export `rm_spectralcore_transform_axes_u`; a single input calls `rm_spectralcore_transform_axes_u_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | complex vector | none | samples: a vector (complex or real as the function needs; an empty vector is allowed) | Finite values; the C library checks them. |
| `std_dev` | complex vector | none | standard uncertainty: one value, or one for each sample | Finite values; the C library checks them. |
| `shape` | vector of counts or indices | C order | vector of the lengths of the axes | Finite values; the C library checks them. |
| `kinds` | vector of integer codes | none | vector with one code for each axis: 0 none, 1 forward, 2 inverse, 3 real | Finite values; the C library checks them. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | As in the meaning: 0 backward, 1 ortho, 2 forward. |

**Result:** out: struct with the C names of the results, with these fields; `out`: column vector, or struct re, im, covariance; `variance`: column vector, or struct re, im, covariance

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | An argument is not valid. | Change the input that the message names. |

**Example:**

```matlab
r = ricemath.spectralcore.transform_axes_u([1; 2; 3; 4], 0.1, [2; 2], [1; 1], 0);
disp(r.out.')
```

```text
   10   -2   -4    0
```

**Method:** The C library does the work.

## Errors

There are two output forms.

- One output: a C status throws an error with the identifier `ricemath:spectralcore:<kind name>`. The kind names are `invalid_input` (status 1), `length` (2), `overflow` (3), `null_pointer` (4) and `internal` (5). The message holds the argument name and the reason of the C library.
- Two outputs: `[out, err] = ricemath_spectralcore_call(name, outnames, spec, ...)` never throws for a C status. `out` is `[]`. `err` is a struct with `status`, `kind_name`, `message` and, when the C library sets them, `argument` and `reason`. On success `err` is `[]`.

## Number types

A double input calls the double export. A single input calls the `_f32` export when it exists, and the result is single. A scalar is broadcast, and the result keeps the shape of the input.

## Accuracy

Each result is the result of the Rust core through the C library. The tests compare the bits of the results with the bits of the Rust core, for double and single. The generated check `python3 -I tools/matlab/gen_mex.py --check` keeps the wrappers equal to the C header.

## Release notes

This version is not published. There is no File Exchange upload.

## Help

Use `help ricemath.spectralcore.fft` in MATLAB or Octave for the text of one function. See [c-api.md](c-api.md) for the C functions.

## Technical notes

- **Lint and tests.** The gate runs `mh_style`, `mh_lint` and `mh_metric --ci` of miss_hit on `matlab/`, the C lint of the gateway, the generated check, and `matlab/tests/run_tests.m`. The run replays every fixture row and compares the bits, the codes and the detail fields with the Rust core. A lint exception needs a reason in the same line.
- **Bits.** The MATLAB wrappers call the C library for every numeric result. They do no MATLAB-side math.

---

https://justanyone.com


### `walsh_hadamard`

**In plain words:** Computes the Walsh-Hadamard transform of real samples. The length is a power of two. The result is real.

**Call:** `ricemath.spectralcore.walsh_hadamard(x, order, norm)` (C export `rm_spectralcore_walsh_hadamard`; a single input calls `rm_spectralcore_walsh_hadamard_f32` when the export exists).

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real vector | none | samples: a vector (the length is a power of two; an empty vector is allowed) | Finite values; the C library checks them. |
| `order` | integer code | none | code of the Walsh-Hadamard order | A code that the C library knows. |
| `norm` | integer code | none | 0 backward, 1 ortho, 2 forward | As in the meaning: 0 backward, 1 ortho, 2 forward. |

**Result:** out: column vector of real values, as long as `x`.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | The length is not a power of two, or the order is not known. | Change the input that the message names. |

**Example:**

```matlab
out = ricemath.spectralcore.walsh_hadamard([1; 1; 1; 1], 0, 0);
```

**Method:** A butterfly of sums and differences on log2(N) levels.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
