# ricemath-spectral-core for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-core/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-core/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-core/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-core/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-core/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-core/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-core/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-core/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-core/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-core/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-core/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-core/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-core/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-spectral-core/blob/main/blood/README.md)

Fourier, cosine and sine transforms for PHP, with exact output uncertainties. It follows the numpy conventions. It calls the C library of `ricemath-spectral-core` with the FFI extension of PHP. It has no other package. PHP 8.2 or later, with `ext-ffi`. Licence: MIT OR Apache-2.0.

## Install

Install command: `composer require ricemath/spectral-core`.

If the registry does not have this version, build it from the source:

1. Build the C library: `cargo build --release -p ricemath-spectral-core-capi`. It makes `target/release/libricemath_spectral_core_capi.so` (`.dylib` on macOS, `ricemath_spectral_core_capi.dll` on Windows).
2. Copy the `php/` folder of this repository into your project, for example to `packages/spectral-core`.
3. Put the C library in `packages/spectral-core/lib/`, or set the environment variable `RICEMATH_SPECTRAL_CORE_LIB` to the path of the file.
4. Add a Composer path repository to the `composer.json` of your project, and require the package by its name and the version `*`:

```json
{
    "repositories": [{"type": "path", "url": "packages/spectral-core"}],
    "require": {"ricemath/spectral-core": "*"}
}
```

Then run `composer update ricemath/spectral-core`.

The library is found in this order: the environment variable `RICEMATH_SPECTRAL_CORE_LIB` (the path of the file), the folder `php/lib/`, the system search of the operating system. When none works, the error message names each place that was tried.

### The FFI extension

The package needs `ext-ffi`. The setting `ffi.enable` has three values: `false`, `true` and `preload` (the default). With `preload`, FFI works in a command line script and in a script that PHP preloads, and not in a script that a web server runs. The package calls `FFI::cdef` when a method runs for the first time, so it does not work from a web request with `preload`.

- For a command line program, the default is enough.
- For a web server (PHP-FPM or Apache), set `ffi.enable=true` in the `php.ini` file or in the pool configuration of the server. Any script of that pool can then call any C function: use this setting only for code that you trust.
- Preloading a script with `opcache.preload` does not change this: the loader of this package does not use `FFI::load` or `FFI::scope`.

Run a script with `php -d ffi.enable=1 script.php` to set the value for one run.

## Example

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\SpectralCore\SpectralCore;

$x = [1, 0, 2, 0, 3, 0, 4, 0];   // four complex samples: re, im, re, im, ...
$r = SpectralCore::fftU($x, [0.5, 0.5]);
for ($i = 0; $i < 4; $i++) {
    printf(
        "y[%d] = %.3f%+.3fi, variance %.3f %.3f %.3f\n",
        $i,
        $r->value[2 * $i],
        $r->value[2 * $i + 1],
        $r->variance[3 * $i],
        $r->variance[3 * $i + 1],
        $r->variance[3 * $i + 2],
    );
}
```

Output:

```text
y[0] = 10.000+0.000i, variance 1.000 1.000 0.000
y[1] = -2.000+2.000i, variance 1.000 1.000 0.000
y[2] = -2.000+0.000i, variance 1.000 1.000 0.000
y[3] = -2.000-2.000i, variance 1.000 1.000 0.000
```

Run it with `php -d ffi.enable=1 example.php`.

## Arrays and uncertainty

A complex array holds `re, im` one after the other, so it has an even length. An array holds PHP `int` or `float` values. Each method has the last argument `$single`. When `$single` is `true`, the method calls the 32-bit form of the C function. The result is a list of PHP `float` values in both cases. A multi-dimensional array is one array in C order, with a `$shape`.

A method with `U` at the end takes `$stdDev`: one standard uncertainty for each sample, or one for all samples, in the unit of the samples. A complex sample has one value for the real part and one for the imaginary part. The errors of two samples are independent. The result is a readonly object. `ComplexU` has `value` and `variance` (for each value: variance of the real part, variance of the imaginary part, covariance). `RealU` has `value` and `stdDev`. For a linear transform these numbers are exact. The `value` part has the same bits as the call without `U`.

## Errors

A bad input throws `RiceMath\SpectralCore\SpectralCoreException`. It has `kind` (an `ErrorKind`: `InvalidInput`, `Length`, `Overflow`, `NullPointer`, `Internal`, or `Library` when the C library cannot be loaded), `argument` (the name of the argument) and `reason`. The program does not stop.

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\SpectralCore\SpectralCore;
use RiceMath\SpectralCore\SpectralCoreException;

try {
    SpectralCore::fftU([1, 0, 2, 0], [-1.0, -1.0]);
} catch (SpectralCoreException $e) {
    echo $e->kind->name, ' ', $e->argument, ' ', $e->reason, "\n";
}
```

Output:

```text
InvalidInput std_dev must be finite and not negative
```

The output has the kind, then the argument `std_dev`, then the reason.

## Functions

All methods are `static` methods of `RiceMath\SpectralCore\SpectralCore`. Choices are enums of the namespace: `Direction` (`Forward`, `Inverse`), `Norm` (`Backward`, `Ortho`, `Forward`), `Kind` (`Dct1` to `Dct8`, `Dst1` to `Dst8`), `Axis` (`None`, `Fft`, `Ifft`) and `Order` (`Natural`, `Sequency`). Samples are in any unit; the result has the same unit. The 32-bit form (`$single`) and the form with uncertainty (`U`) share the line of the method.

| Method | Inputs | Result |
|---|---|---|
| `dftDirect`, `dftDirectU` | complex `$x`, `$direction`, `$norm` | the direct sum, any length: complex list of the same length, in the unit of `$x` |
| `fft`, `fftU` | complex `$x`, `$direction`, `$norm` | the fast transform, any length: complex list of the same length, in the unit of `$x` |
| `rfft`, `rfftU` | real `$x`, `$norm` | `n / 2 + 1` complex values, in the unit of `$x` |
| `irfft`, `irfftU` | `n / 2 + 1` complex values, `$n`, `$norm` | `$n` real values, in the unit of the input |
| `realTransform`, `realTransformU` | real `$x`, `$kind`, `$norm` | cosine or sine transform: real list of the same length, in the unit of `$x` |
| `inverseRealTransform` | real `$x`, `$kind`, `$norm` | the inverse cosine or sine transform, in the unit of `$x` |
| `fftn`, `fftnU` | complex `$x`, `$shape`, `$axes`, `$direction`, `$norm` | transform over some axes: complex list of the same shape, in the unit of `$x` |
| `rfftn`, `rfftnU` | real `$x`, `$shape`, `$axes`, `$norm` | the half spectrum as `re, im` pairs. The last of `$axes` has `n / 2 + 1` bins. In the unit of `$x`. |
| `irfftn`, `irfftnU` | half spectrum `$x`, `$shape` of the real result, `$axes`, `$norm` | the real values, in the unit of the input. `irfftnU` gives `RealU`. |
| `transformAxes`, `transformAxesU` | complex `$x`, `$shape`, `$kinds` (`Axis` or `Kind` for each axis), `$norm` | a different transform on each axis, in the unit of `$x` |
| `fftBatch`, `fftBatchU` | complex `$x`, `$offsets`, `$direction`, `$norm` | rows of unequal length (a batch); row i is the complex values `$offsets[i]` to `$offsets[i + 1]`, in the unit of `$x` |
| `hartley`, `hartleyU` | real `$x`, `$norm` | the real Hartley transform, `sum x(j) (cos + sin)(2 pi j k / n)`, in the unit of `$x`. `hartleyU` gives `RealU`. |
| `inverseHartley` | real `$x`, `$norm` | the inverse Hartley transform, in the unit of `$x` |
| `mdct`, `imdct` | `$x`, `$window` of `2n` values | `n` coefficients, or `2n` windowed samples for `imdct`. The window is the caller's. |
| `walshHadamard`, `inverseWalshHadamard` | real `$x` of power-of-two length, `$order`, `$norm` | the Walsh-Hadamard transform in natural or sequency order, in the unit of `$x` |
| `fftfreq` | `$n`, `$spacing` | `$n` frequencies in 1 / (unit of `$spacing`) |
| `rfftfreq` | `$n`, `$spacing` | `$n / 2 + 1` frequencies in 1 / (unit of `$spacing`) |
| `fftshift`, `ifftshift` | complex `$x`, `$shape`, `$axes` | a shifted copy of `$x`, in the unit of `$x` |
| `polar` | `$re`, `$im`, `$varRe`, `$varIm`, `$covariance` | `Polar`: amplitude (unit of `$re`) and phase (radians) with standard uncertainties, by the first derivative. It throws for a value that is zero within its uncertainty. |
| `nextFastLen` | `$n` | the next length that is a product of 2, 3 and 5 (a count, no unit) |

`Kind` `Dct5` to `Dct8` and `Dst5` to `Dst8` are the types V to VIII, besides types I to IV. The real transforms use the unnormalised form of `scipy.fft`.

### Functions with no PHP method

Each method sizes its own buffers, so the caller needs no scratch size. These C functions have no PHP method of their own:

- `fft_scratch_len`
- `real_scratch_len`
- `fftn_scratch_len`
- `rfftn_scratch_len`
- `irfftn_scratch_len`
- `transform_axes_scratch_len`
- `fft_batch_scratch_len`

## Release notes

The first release has every function of the C library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

The forms of this language come with its own task: `rfft_ratio`, `rfft_i64`, `rfftn_ratio`, `rfftn_i64`.
