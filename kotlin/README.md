# ricemath-spectral-core for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-core/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-core/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-core/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-core/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-core/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-core/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-core/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-core/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-core/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-core/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-core/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-core/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-core/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-spectral-core/blob/main/blood/README.md)

Fourier, cosine and sine transforms for Kotlin, with exact output uncertainties. It follows the numpy conventions. It is a thin layer over the Java package of `ricemath-spectral-core`, which calls the C library. The layer has named and default arguments and results with field names. It does no calculation. For the desktop and server JVM, Java 22 or later. It is not for Android. Licence: MIT OR Apache-2.0.

## Install

Build the package from the source folder with `javac` and `kotlinc`. You need a JDK 22 or later and `kotlinc`.

1. Build the C library: `cargo build --release -p ricemath-spectral-core-capi`. It makes `target/release/libricemath_spectral_core_capi.so` (`.dylib` on macOS, `ricemath_spectral_core_capi.dll` on Windows).
2. Compile the Java classes: `javac --release 22 -d classes $(find java/src/main/java -name '*.java')`.
3. Compile the Kotlin layer: `kotlinc -jvm-target 22 -cp classes -d classes kotlin/src/main/kotlin`.
4. Compile your program with `kotlinc -jvm-target 22 -cp classes -d out Example.kt`.
5. Run it with `java --enable-native-access=ALL-UNNAMED -Dricemath.spectral-core.lib=target/release/libricemath_spectral_core_capi.so -cp out:classes:<kotlin-stdlib.jar> ExampleKt`. The file `kotlin-stdlib.jar` is in the `lib` folder of your Kotlin install.

The library is found in this order: the system property `ricemath.spectral-core.lib` (the path of the file), the environment variable `RICEMATH_SPECTRAL_CORE_LIB`, the system library path.

## Example

```kotlin
import com.ricemath.spectralcore.kotlin.fftU

fun main() {
    val x = doubleArrayOf(1.0, 0.0, 2.0, 0.0, 3.0, 0.0, 4.0, 0.0)   // four complex samples: re, im, re, im, ...
    val r = fftU(x, stdDev = doubleArrayOf(0.5, 0.5))
    for (i in 0 until 4) {
        println(
            "y[%d] = %.3f%+.3fi, variance %.3f %.3f %.3f".format(
                i, r.value[2 * i], r.value[2 * i + 1],
                r.variance[3 * i], r.variance[3 * i + 1], r.variance[3 * i + 2],
            ),
        )
    }
}
```

Output:

```text
y[0] = 10.000+0.000i, variance 1.000 1.000 0.000
y[1] = -2.000+2.000i, variance 1.000 1.000 0.000
y[2] = -2.000+0.000i, variance 1.000 1.000 0.000
y[3] = -2.000-2.000i, variance 1.000 1.000 0.000
```

## Arrays and uncertainty

A complex array holds `re, im` one after the other, so it has an even length. Use `DoubleArray` for 64-bit numbers and `FloatArray` for 32-bit numbers. Every function has both forms, except `nextFastLen`. A multi-dimensional array is one array in C order, with a `shape`.

A function with `U` at the end takes `stdDev`: one standard uncertainty for each sample, or one for all samples, in the unit of the samples. A complex sample has one value for the real part and one for the imaginary part. The errors of two samples are independent. The result has field names: `ComplexU` has `value` and `variance` (for each value: variance of the real part, of the imaginary part, covariance). `RealU` has `value` and `stdDev`. The 32-bit forms are `ComplexUF` and `RealUF`. For a linear transform these numbers are exact. The `value` part has the same bits as the call without `U`.

`polar` gives `Polar` (`PolarF` for `FloatArray` input) with `amplitude`, `amplitudeStdDev`, `phase` (radians) and `phaseStdDev`. It uses the first derivative. It throws for a value that is zero within its uncertainty.

## Errors

A bad input throws `SpectralException`. It is unchecked. It has `kind()` (`ErrorKind.INVALID_INPUT`, `LENGTH`, `OVERFLOW`, `NULL_POINTER` or `INTERNAL`), `argument()` (the name of the argument) and `reason()`. The program does not stop.

```kotlin
try {
    fftU(x, stdDev = doubleArrayOf(-1.0, -1.0))
} catch (e: SpectralException) {
    println("${e.kind()} ${e.argument()} ${e.reason()}")
}
```

Output: `INVALID_INPUT std_dev must be finite and not negative` (the kind, then the argument `std_dev`, then the reason).

## Functions

Choices are enums: `Direction` (`FORWARD`, `INVERSE`), `Norm` (`BACKWARD`, `ORTHO`, `FORWARD`), `Kind` (`DCT1` to `DCT8`, `DST1` to `DST8`), `Order` (`NATURAL`, `SEQUENCY`) and `Axis` (`NONE`, `FFT`, `IFFT`, or a cosine or sine kind). The default is `Direction.FORWARD`, `Norm.BACKWARD` and `Order.NATURAL`. All functions are top-level and safe to call from several threads. Samples are in any unit; the result has the same unit. Each line below is for the `DoubleArray` form and the `FloatArray` form.

| Function | Inputs | Result |
|---|---|---|
| `dftDirect` | complex `x`, `direction`, `norm` | the direct sum, any length: complex array of the same length |
| `dftDirectU` | complex `x`, `stdDev`, `direction`, `norm` | `ComplexU` of the same length |
| `fft` | complex `x`, `direction`, `norm` | the fast transform, any length: complex array of the same length |
| `fftU` | complex `x`, `stdDev`, `direction`, `norm` | `ComplexU` of the same length |
| `rfft` | real `x`, `norm` | `n / 2 + 1` complex values |
| `rfftU` | real `x`, `stdDev`, `norm` | `ComplexU` with `n / 2 + 1` values |
| `irfft` | `n / 2 + 1` complex values, `n`, `norm` | `n` real values |
| `irfftU` | `n / 2 + 1` complex values, `stdDev`, `n`, `norm` | `RealU` with `n` values |
| `realTransform` | real `x`, `kind`, `norm` | cosine or sine transform, types I to VIII: real array of the same length |
| `realTransformU` | real `x`, `stdDev`, `kind`, `norm` | `RealU` of the same length |
| `inverseRealTransform` | real `x`, `kind`, `norm` | the inverse cosine or sine transform |
| `fftn` | complex `x`, `shape`, `axes`, `direction`, `norm` | transform over some axes: complex array of the same shape |
| `fftnU` | complex `x`, `stdDev`, `shape`, `axes`, `direction`, `norm` | `ComplexU` of the same shape |
| `transformAxes` | complex `x`, `shape`, `kinds` (an array of `Axis`), `norm` | a different transform on each axis |
| `transformAxesU` | complex `x`, `stdDev`, `shape`, `kinds`, `norm` | `ComplexU` |
| `fftBatch` | complex `x`, `offsets`, `direction`, `norm` | rows of unequal length (a batch call); row i is the complex values `offsets[i]` to `offsets[i + 1]` |
| `fftBatchU` | complex `x`, `stdDev`, `offsets`, `direction`, `norm` | `ComplexU` for the rows of the batch |
| `fftfreq` | `n`, `spacing` | `n` frequencies in 1 / (unit of `spacing`) |
| `rfftfreq` | `n`, `spacing` | `n / 2 + 1` frequencies |
| `fftshift` | complex `x`, `shape`, `axes` | a shifted copy of `x` |
| `ifftshift` | complex `x`, `shape`, `axes` | the inverse shift of `x` |
| `polar` | `re`, `im`, `varRe`, `varIm`, `covariance` | `Polar` (`PolarF` for `Float`): amplitude and phase (radians) with standard uncertainties |
| `rfftn` | real `x`, `shape`, `axes`, `norm` | the half spectrum as `re, im` pairs; the last of `axes` has `n / 2 + 1` bins |
| `rfftnU` | real `x`, `stdDev`, `shape`, `axes`, `norm` | `ComplexU` of the half spectrum |
| `irfftn` | half spectrum `x`, `shape` of the real result, `axes`, `norm` | the real values |
| `irfftnU` | half spectrum `x`, `stdDev`, `shape`, `axes`, `norm` | `RealU` |
| `hartley` | real `x`, `norm` | the real Hartley transform, `sum x(j) (cos + sin)(2 pi j k / n)` |
| `inverseHartley` | real `x`, `norm` | the inverse Hartley transform |
| `hartleyU` | real `x`, `stdDev`, `norm` | `RealU` |
| `mdct` | `x`, `window` of `2n` values | `n` coefficients. The window is the caller's. |
| `imdct` | `n` coefficients, `window` of `2n` values | `2n` windowed samples |
| `walshHadamard` | real `x` of power-of-two length, `order`, `norm` | the Walsh-Hadamard transform in natural or sequency order |
| `inverseWalshHadamard` | real `x` of power-of-two length, `order`, `norm` | the inverse Walsh-Hadamard transform |
| `nextFastLen` | `n` (a `Long`) | the next length that is a product of 2, 3 and 5 (a `Long`; no `FloatArray` form) |

The real transforms use the unnormalised form of `scipy.fft`. For the full rules of each function, see the page [functions](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/functions.md).

### Functions with no Kotlin function

These C functions have no Kotlin function. Each function sizes its own buffers, so the caller needs no scratch size. The list is in `kotlin/not-in-this-package.tsv`.

- `fft_scratch_len`
- `real_scratch_len`
- `fftn_scratch_len`
- `transform_axes_scratch_len`
- `fft_batch_scratch_len`
- `rfftn_scratch_len`
- `irfftn_scratch_len`

## Release notes

The package has every function of the C library, except the scratch size functions above.

## Source

https://github.com/ricemath/ricemath-spectral-core/tree/main/kotlin

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

The forms of this language come with its own task: `rfft_ratio`, `rfft_i64`, `rfftn_ratio`, `rfftn_i64`.
