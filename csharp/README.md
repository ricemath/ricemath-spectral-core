# ricemath-spectral-core for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-core/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-core/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-core/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-core/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-core/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-core/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-core/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-core/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-core/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-core/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-core/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-core/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-core/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-spectral-core/blob/main/blood/README.md)

Fourier, cosine and sine transforms for .NET, with exact output uncertainties. It follows the numpy conventions. It calls the C library of `ricemath-spectral-core` with source-generated P/Invoke (`LibraryImport`). It has no other package. .NET 10 or later. Licence: MIT OR Apache-2.0.

## Install

```sh
dotnet add package RiceMath.SpectralCore
```

If the registry does not have this version, build it from the source:

1. Build the C library: `cargo build --release -p ricemath-spectral-core-capi`. It makes `target/release/libricemath_spectral_core_capi.so` (`.dylib` on macOS, `ricemath_spectral_core_capi.dll` on Windows).
2. Build the assembly: `dotnet build csharp/src/RiceMath.SpectralCore.csproj`.
3. Add it to your project: `dotnet add reference csharp/src/RiceMath.SpectralCore.csproj`.
4. Set the environment variable `RICEMATH_SPECTRAL_CORE_LIB` to the path of the C library.

The loader looks for the library in this order:

1. The file named by the environment variable `RICEMATH_SPECTRAL_CORE_LIB`.
2. The library of the package, in `runtimes/<rid>/native/`, or beside the program.
3. The system search path.

When none works, the error names the variable and the file name it expects (`libricemath_spectral_core_capi.so`, `libricemath_spectral_core_capi.dylib` or `ricemath_spectral_core_capi.dll`).

## Example

```csharp
using RiceMath.SpectralCore;

double[] x = [1, 0, 2, 0, 3, 0, 4, 0];   // four complex samples: re, im, re, im, ...
ComplexU r = SpectralCore.FftU(x, [0.5, 0.5]);
for (int i = 0; i < 4; i++)
{
    Console.WriteLine($"y[{i}] = {r.Value[2 * i]:F3}{r.Value[2 * i + 1]:+0.000;-0.000}i, variance {r.Variance[3 * i]:F3} {r.Variance[3 * i + 1]:F3} {r.Variance[3 * i + 2]:F3}");
}
```

Output:

```text
y[0] = 10.000+0.000i, variance 1.000 1.000 0.000
y[1] = -2.000+2.000i, variance 1.000 1.000 0.000
y[2] = -2.000+0.000i, variance 1.000 1.000 0.000
y[3] = -2.000-2.000i, variance 1.000 1.000 0.000
```

F#:

```fsharp
open RiceMath.SpectralCore

let y = SpectralCore.Fft(System.ReadOnlySpan<double>([| 1.0; 0.0; 2.0; 0.0; 3.0; 0.0; 4.0; 0.0 |]))
printfn "%A" y   // [|10.0; 0.0; -2.0; 2.0; -2.0; 0.0; -2.0; -2.0|]
```

Visual Basic:

```vb
Imports RiceMath.SpectralCore

Module Example
    Sub Main()
        Dim x As Double() = {1, 0, 2, 0, 3, 0, 4, 0}
        Dim y As Double() = SpectralCore.Fft(x)
        Console.WriteLine(String.Join(" ", y))   ' 10 0 -2 2 -2 0 -2 -2
    End Sub
End Module
```

## Arrays and uncertainty

A complex array holds `re, im` one after the other, so it has an even length. Use `double` for 64-bit numbers and `float` for 32-bit numbers. Every method has both forms, except `NextFastLen`. A multi-dimensional array is one array in C order, with a `shape`.

A method with `U` at the end takes `stdDev`: one standard uncertainty for each sample, or one for all samples, in the unit of the samples. A complex sample has one value for the real part and one for the imaginary part. The errors of two samples are independent. The result is a record: `ComplexU` has `Value` and `Variance` (for each value: variance of the real part, of the imaginary part, covariance). `RealU` has `Value` and `StdDev`. The 32-bit forms are `ComplexUF` and `RealUF`. For a linear transform these numbers are exact. The `Value` part has the same bits as the call without `U`.

## Errors

A bad input throws `SpectralCoreException`. It has `Kind` (`ErrorKind.InvalidInput`, `Length`, `Overflow`, `NullPointer` or `Internal`), `Argument` (the name of the argument) and `Reason`. The program does not stop. A status code of the C library never reaches your code as a number.

```csharp
try
{
    SpectralCore.FftU(x, [-1.0, -1.0]);
}
catch (SpectralCoreException e)
{
    Console.WriteLine($"{e.Kind} {e.Argument} {e.Reason}");
}
```

Output: `InvalidInput std_dev must be finite and not negative` (the kind, then the argument `std_dev`, then the reason).

## Functions

Choices are enums: `Direction` (`Forward`, `Inverse`), `Norm` (`Backward`, `Ortho`, `Forward`), `Kind` (`Dct1` to `Dct4`, `Dst1` to `Dst4`) and `Axis` (`None`, `Fft`, `Ifft`, or a `Kind` name). All methods are `static` and safe to call from several threads. Samples are in any unit; the result has the same unit.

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

The real transforms use the unnormalised form of `scipy.fft`.

### Functions with no C# method

The C library has no callback, so no method takes a delegate. These C functions have no C# method. Each method sizes its own buffers, so the caller needs no scratch size:

- `fft_scratch_len`
- `real_scratch_len`
- `fftn_scratch_len`
- `transform_axes_scratch_len`
- `fft_batch_scratch_len`

## Release notes

The package has every function of the C library.

## Source

https://github.com/ricemath/ricemath-spectral-core/tree/main/csharp


# RiceMath.SpectralCore NuGet package

Fourier, cosine and sine transforms with exact output uncertainties.
The package holds the C library. You install no other library.

## Install

## Platforms

The package holds the C library in `runtimes/<rid>/native/` for these platforms:

- linux-x64
- linux-arm64
- osx-x64
- osx-arm64
- win-x64

`.github/workflows/nuget.yml` builds all five. No listed platform is missing.
The .NET loader finds the file in `runtimes/<rid>/native/` with no setting.
Other platforms (for example linux-musl) are not built.
For one of them, build the C library and set `RICEMATH_SPECTRAL_CORE_LIB` to its path.

## Licence

MIT OR Apache-2.0. Project page: https://ricemath.com

## Functions with no method

The C library has scratch-size functions. They have no .NET method, because the binding
allocates its own memory. Each has its reason here:

- `fft_scratch_len`: the binding sizes its scratch memory itself.
- `real_scratch_len`: the binding sizes its scratch memory itself.
- `fftn_scratch_len`: the binding sizes its scratch memory itself.
- `transform_axes_scratch_len`: the binding sizes its scratch memory itself.
- `fft_batch_scratch_len`: the binding sizes its scratch memory itself.
- `rfftn_u_f32`: no 32-bit form with uncertainty in this binding yet; use the 64-bit `rfftn_u` method.
- `irfftn_u_f32`: no 32-bit form with uncertainty in this binding yet; use the 64-bit `irfftn_u` method.
- `hartley_u_f32`: no 32-bit form with uncertainty in this binding yet; use the 64-bit `hartley_u` method.
- `rfftn_scratch_len`: the binding sizes its scratch memory itself.
- `irfftn_scratch_len`: the binding sizes its scratch memory itself.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

The forms of this language come with its own task: `rfft_ratio`, `rfft_i64`, `rfftn_ratio`, `rfftn_i64`.
