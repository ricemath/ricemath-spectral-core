# ricemath-spectral-core for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-core/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-core/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-core/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-core/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-core/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-core/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-spectral-core/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-core/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-core/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/under-construction.md#vb)

Fourier, cosine and sine transforms for Java, with exact output uncertainties. It follows the numpy conventions. It calls the C library of `ricemath-spectral-core` with the Foreign Function and Memory API (`java.lang.foreign`). It has no JNI code and no other package. Java 22 or later. Licence: MIT OR Apache-2.0. 

## Install

Until then, build it from the source:

1. Build the C library: `cargo build --release -p ricemath-spectral-core-capi`. It makes `target/release/libricemath_spectral_core_capi.so` (`.dylib` on macOS, `ricemath_spectral_core_capi.dll` on Windows).
2. Compile the package: `javac --release 22 -d classes $(find java/src/main/java -name '*.java')`.
3. Make the jar: `jar --create --file ricemath-spectral-core.jar -C classes .`
4. Run your program with `--enable-native-access=ALL-UNNAMED`, put the jar on the class path, and set the system property `ricemath.spectral-core.lib` to the path of the C library, for example `-Dricemath.spectral-core.lib=target/release/libricemath_spectral_core_capi.so`.

When the package is on Maven Central, this command installs it:

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-spectral-core</artifactId>
  <version>0.1.0</version>
</dependency>
```

Gradle: `implementation("com.ricemath:ricemath-spectral-core:0.1.0")`.

The jar will hold the C library for these platforms: linux-x86_64, linux-aarch64, macos-x86_64, macos-aarch64, windows-x86_64, windows-aarch64. Other platforms: build the C library and set the property above.

The library is found in this order: the system property `ricemath.spectral-core.lib` (the path of the file), the environment variable `RICEMATH_SPECTRAL_CORE_LIB`, a library packed in the jar, the system library path. When none works, the error message names the property and the file name to use.

## Example

```java
import com.ricemath.spectralcore.SpectralCore;
import com.ricemath.spectralcore.SpectralCore.Direction;
import com.ricemath.spectralcore.SpectralCore.Norm;

public class Example {
    public static void main(String[] args) {
        double[] x = {1, 0, 2, 0, 3, 0, 4, 0};   // four complex samples: re, im, re, im, ...
        SpectralCore.ComplexU r = SpectralCore.fftU(x, new double[] {0.5, 0.5}, Direction.FORWARD, Norm.BACKWARD);
        for (int i = 0; i < 4; i++) {
            System.out.printf("y[%d] = %.3f%+.3fi, variance %.3f %.3f %.3f%n", i, r.value()[2 * i],
                r.value()[2 * i + 1], r.variance()[3 * i], r.variance()[3 * i + 1], r.variance()[3 * i + 2]);
        }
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

A complex array holds `re, im` one after the other, so it has an even length. Use `double[]` for 64-bit numbers and `float[]` for 32-bit numbers. Every method has both forms, except `nextFastLen`. A multi-dimensional array is one array in C order, with a `shape`.

A method with `U` at the end takes `stdDev`: one standard uncertainty for each sample, or one for all samples, in the unit of the samples. A complex sample has one value for the real part and one for the imaginary part. The errors of two samples are independent. The result is a record: `ComplexU` has `value` and `variance` (for each value: variance of the real part, of the imaginary part, covariance). `RealU` has `value` and `stdDev`. The 32-bit forms are `ComplexUF` and `RealUF`. For a linear transform these numbers are exact. The `value` part has the same bits as the call without `U`.

## Errors

A bad input throws `SpectralException`. It is unchecked. It has `kind()` (`INVALID_INPUT`, `LENGTH`, `OVERFLOW`, `NULL_POINTER` or `INTERNAL`), `argument()` (the name of the argument) and `reason()`. The program does not stop.

```java
try {
    SpectralCore.fftU(x, new double[] {-1.0, -1.0}, Direction.FORWARD, Norm.BACKWARD);
} catch (SpectralException e) {
    System.out.println(e.kind() + " " + e.argument() + " " + e.reason());
}
```

Output: `INVALID_INPUT std_dev must be finite and not negative` (the kind, then the argument `std_dev`, then the reason).

## Functions

Choices are enums of `SpectralCore`: `Direction` (`FORWARD`, `INVERSE`), `Norm` (`BACKWARD`, `ORTHO`, `FORWARD`), `Kind` (`DCT1` to `DCT4`, `DST1` to `DST4`) and `Axis` (`NONE`, `FFT`, `IFFT`, or a `Kind` name). All methods are `static` and safe to call from several threads. Samples are in any unit; the result has the same unit.

| Method | Inputs | Result |
|---|---|---|
| `dftDirect`, `dftDirectU` | complex `x`, `direction`, `norm` | the direct sum, any length: complex array of the same length |
| `fft`, `fftU` | complex `x`, `direction`, `norm` | the fast transform, any length: complex array of the same length |
| `rfft`, `rfftU` | real `x`, `norm` | `n / 2 + 1` complex values |
| `irfft`, `irfftU` | `n / 2 + 1` complex values, `norm`, `n` | `n` real values |
| `realTransform`, `realTransformU` | real `x`, `kind`, `norm` | cosine or sine transform: real array of the same length |
| `inverseRealTransform` | real `x`, `kind`, `norm` | the inverse cosine or sine transform |
| `fftn`, `fftnU` | complex `x`, `shape`, `axes`, `direction`, `norm` | transform over some axes: complex array of the same shape |
| `transformAxes`, `transformAxesU` | complex `x`, `shape`, `Axis[] kinds`, `norm` | a different transform on each axis |
| `fftBatch`, `fftBatchU` | complex `x`, `offsets`, `direction`, `norm` | rows of unequal length; row i is the complex values `offsets[i]` to `offsets[i + 1]` |
| `fftfreq` | `n`, `spacing` | `n` frequencies in 1 / (unit of `spacing`) |
| `rfftfreq` | `n`, `spacing` | `n / 2 + 1` frequencies |
| `fftshift`, `ifftshift` | complex `x`, `shape`, `axes` | a shifted copy of `x` |
| `polar` | `re`, `im`, `varRe`, `varIm`, `covariance` | `Polar` (`PolarF` for `float`): amplitude and phase (radians) with standard uncertainties, by the first derivative. It throws for a value that is zero within its uncertainty. |
| `rfftn`, `rfftnU` | real `x`, `shape`, `axes`, `norm` | the half spectrum as `re, im` pairs. The last of `axes` has `n / 2 + 1` bins. `rfftnU` also takes `stdDev` and gives the variances. |
| `irfftn`, `irfftnU` | half spectrum `x`, `shape` of the real result, `axes`, `norm` | the real values. `irfftnU` gives `RealU` (`RealUF` for `float`). |
| `hartley`, `inverseHartley`, `hartleyU` | real `x`, `norm` | the real Hartley transform, `sum x(j) (cos + sin)(2 pi j k / n)`, and its inverse. `hartleyU` gives `RealU`. |
| `mdct`, `imdct` | `x`, `window` of `2n` values | `n` coefficients, or `2n` windowed samples for `imdct`. The window is the caller's. |
| `walshHadamard`, `inverseWalshHadamard` | real `x` of power-of-two length, `Order`, `norm` | the Walsh-Hadamard transform in natural or sequency order. |
| `realTransform` | `Kind` `DCT5` to `DCT8`, `DST5` to `DST8` | the types V to VIII, besides types I to IV. |
| `nextFastLen` | `n` | the next length that is a product of 2, 3 and 5 |

Examples that `NewTransformsTest` checks:

- `walshHadamard(new double[] {1, 0, 0, 0}, Order.NATURAL, Norm.BACKWARD)` gives `{1, 1, 1, 1}`.
- `hartley(new double[] {1, 0, 0, 0}, Norm.BACKWARD)` gives `{1, 1, 1, 1}`.
- `rfftn(new double[] {1, 2, 3, 4}, new int[] {2, 2}, new int[] {0, 1}, Norm.BACKWARD)` gives the pairs `(10, 0), (-2, 0), (-4, 0), (0, 0)`.

A bad input throws `SpectralException`. `Kind.INVALID_INPUT` names a length that is not a power of two for `walshHadamard`, an axis outside the shape, or a negative standard uncertainty. `Kind.LENGTH` names a wrong `window` length for `mdct` or a shape that does not fit `x`.

The real transforms use the unnormalised form of `scipy.fft`.

### Functions with no Java method

The C library has no callback, so no Java method needs a functional interface. These C functions have no Java method. Each method sizes its own buffers, so the caller needs no scratch size:

- `fft_scratch_len`
- `real_scratch_len`
- `fftn_scratch_len`
- `transform_axes_scratch_len`
- `fft_batch_scratch_len`
- `rfftn_scratch_len`
- `irfftn_scratch_len`

## Release notes

Not published yet. The first release has every function of the C library.

## Source

https://github.com/ricemath/ricemath-spectral-core/tree/main/java

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
