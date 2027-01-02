# ricemath-spectral-core for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-core/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-core/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-core/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-core/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-core/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-core/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-core/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-core/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-core/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-core/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-core/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-core/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-core/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-spectral-core/blob/main/blood/README.md)

Fourier, cosine and sine transforms for Visual Basic (VB.NET), with exact output uncertainties. It follows the numpy conventions. A Visual Basic program calls the .NET assembly `RiceMath.SpectralCore`, which calls the C library of `ricemath-spectral-core`. For VB.NET on .NET 10 or later. Licence: MIT OR Apache-2.0.

VBA in Office is not covered by this page. For Excel, read the page [Excel](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/excel.md).

## Install

```sh
dotnet add package RiceMath.SpectralCore
```

If the registry does not have this version, build it from the source:

1. Build the C library: `cargo build --release -p ricemath-spectral-core-capi`. It makes `target/release/libricemath_spectral_core_capi.so` (`.dylib` on macOS, `ricemath_spectral_core_capi.dll` on Windows).
2. Add a project reference to the assembly in your `.vbproj`: `<ProjectReference Include="csharp/src/RiceMath.SpectralCore.csproj" />`.
3. Set the environment variable `RICEMATH_SPECTRAL_CORE_LIB` to the path of the built C library.

## Example

```vb
Imports System
Imports RiceMath.SpectralCore

Module Example
    Sub Main()
        Dim x As Double() = {1, 0, 2, 0, 3, 0, 4, 0}
        Dim sd As Double() = {0.5, 0.5}
        Dim r As ComplexU = SpectralCore.FftU(x, sd)
        For i As Integer = 0 To 3
            Console.WriteLine("y[{0}] = {1:F3}{2:+0.000;-0.000}i, variance {3:F3} {4:F3} {5:F3}", i, r.Value(2 * i), r.Value(2 * i + 1), r.Variance(3 * i), r.Variance(3 * i + 1), r.Variance(3 * i + 2))
        Next
        Try
            SpectralCore.FftU(x, New Double() {-1.0, -1.0})
        Catch e As SpectralCoreException
            Console.WriteLine("{0} {1} {2}", e.Kind, e.Argument, e.Reason)
        End Try
    End Sub
End Module
```

Output:

```text
y[0] = 10.000+0.000i, variance 1.000 1.000 0.000
y[1] = -2.000+2.000i, variance 1.000 1.000 0.000
y[2] = -2.000+0.000i, variance 1.000 1.000 0.000
y[3] = -2.000-2.000i, variance 1.000 1.000 0.000
InvalidInput std_dev must be finite and not negative
```

## Errors

A bad input throws `SpectralCoreException`. It has `Kind` (`ErrorKind.InvalidInput`, `Length`, `Overflow`, `NullPointer` or `Internal`), `Argument` (the name of the argument) and `Reason`. Use `Try` and `Catch` as in the example. The program does not stop. The last line of the example output shows the kind, then the argument `std_dev`, then the reason.

## Uncertainty

A function with `U` at the end takes `stdDev`: one standard uncertainty for each sample, or one for all samples, in the unit of the samples. A complex sample has one value for the real part and one for the imaginary part. The result `ComplexU` has `Value` and `Variance`. For each complex value, `Variance` has three numbers: the variance of the real part, the variance of the imaginary part, and the covariance. The result `RealU` has `Value` and `StdDev`. The 32-bit forms use `Single`: `ComplexUF` and `RealUF`. The `Value` part has the same bits as the call without `U`.

## Functions

All functions are `Shared` methods of the class `SpectralCore`. Complex arrays hold `re, im` one after the other. Every function has a `Double` form and a `Single` form, except `NextFastLen`. The table is the table of the C# page.

| Method | Inputs | Result |
|---|---|---|
| `DftDirect`, `DftDirectU` | complex `x`, `direction`, `norm` | the direct sum, any length: complex array of the same length |
| `Fft`, `FftU` | complex `x`, `direction`, `norm` | the fast transform, any length: complex array of the same length |
| `Rfft`, `RfftU` | real `x`, `norm` | `n / 2 + 1` complex values |
| `Irfft`, `IrfftU` | `n / 2 + 1` complex values, `n`, `norm` | `n` real values |
| `RealTransform`, `RealTransformU` | real `x`, `kind`, `norm` | cosine or sine transform: real array of the same length |
| `InverseRealTransform` | real `x`, `kind`, `norm` | the inverse cosine or sine transform |
| `Hartley`, `HartleyU`, `InverseHartley` | real `x`, `norm` | Hartley transform (sum of x[j] * (cos + sin)(2 pi j k / n)): real array of the same length |
| `WalshHadamard`, `InverseWalshHadamard` | real `x` (length a power of 2), `order`, `norm` | Walsh-Hadamard transform, natural or sequency order: real array of the same length |
| `Mdct`, `Imdct` | real `x`, `window` (length 2N) | MDCT of 2N samples to N coefficients, and back to 2N samples (overlap-add by N) |
| `Rfftn`, `RfftnU`, `Irfftn`, `IrfftnU` | real `x` (or half spectrum), `shape`, `axes`, `norm` | real transform over some axes; the last axis has n / 2 + 1 bins |
| `Fftn`, `FftnU` | complex `x`, `shape`, `axes`, `direction`, `norm` | transform over some axes: complex array of the same shape |
| `TransformAxes`, `TransformAxesU` | complex `x`, `shape`, `kinds`, `norm` | a different transform on each axis |
| `FftBatch`, `FftBatchU` | complex `x`, `offsets`, `direction`, `norm` | rows of unequal length; row i is the complex values `offsets[i]` to `offsets[i + 1]` |
| `FftFreq` | `n`, `spacing` | `n` frequencies in 1 / (unit of `spacing`) |
| `RfftFreq` | `n`, `spacing` | `n / 2 + 1` frequencies |
| `FftShift`, `IfftShift` | complex `x`, `shape`, `axes` | a shifted copy of `x` |
| `Polar` | `re`, `im`, `varRe`, `varIm`, `covariance` | `PolarValue` (`PolarValueF` for `float`): amplitude and phase (radians) with standard uncertainties, by the first derivative. It throws for a value that is zero within its uncertainty. |
| `NextFastLen` | `n` | the next length that is a product of 2, 3 and 5 |

## Release notes

The package has every function of the C library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
