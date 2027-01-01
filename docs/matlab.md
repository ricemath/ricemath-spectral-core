# MATLAB and Octave functions of ricemath-spectral-core

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-core/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-core/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-core/bl <<cut 1363 chars by kit>>


This library finds the frequencies that are hidden in a list of numbers, for example the tones in a recording or the repeat pattern in a measurement. It does this for lists of any length, and it can also tell you how sure you can be of each <<cut 99 chars by kit>>

## Install

Build it from the repository:

**Build with Octave.** Use these commands:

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

The `checkcode` check is a check that you can run.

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

**Result:** out: struct with the C names of the results, with these fields; `out`: column vector, or struct re, im, covariance; `variance`: column vector, or struct re, im, covariance. In the C core: `out` has the same bits as the result of <<cut 132 chars by kit>>

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `ricemath:spectralcore:invalid_input`, `:length`, `:overflow` | dft_direct fails, `std_dev` has a wrong length or a value that is negative or not finite, or `variance` has a wrong length. The outputs are then unchanged. | Change the input <<cut 26 chars by kit>>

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

**In plain words:** Finds which frequencies a list of c
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 60627 bytes)
