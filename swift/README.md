# ricemath-spectral-core for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-core/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-core/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-core/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-core/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-core/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-core/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-core/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-core/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-core/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-core/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-core/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-core/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-core/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-spectral-core/blob/main/blood/README.md)

Fourier, cosine and sine transforms for Swift 6 on Linux, with exact output uncertainties. It follows the numpy conventions. It calls the C library of `ricemath-spectral-core`. The package has no other dependency. Licence: MIT OR Apache-2.0.

This release is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

## Install

Install command: add the `swift/` folder as a path dependency in `Package.swift`.

If the registry does not have this version, build it from the source: Build the C library with cargo, then use the `swift/` folder as a path dependency.

1. Build the C library: `cargo build --release -p ricemath-spectral-core-capi`. It makes `target/release/libricemath_spectral_core_capi.so`.
2. In the `Package.swift` of your program, add the dependency and the product:

```swift
dependencies: [
    .package(path: "path/to/ricemath-spectral-core/swift"),
],
targets: [
    .executableTarget(name: "MyProgram", dependencies: [
        .product(name: "RiceMathSpectralCore", package: "swift"),
    ]),
]
```

3. Tell the linker where the C library is: `swift build -Xlinker -L -Xlinker path/to/target/release -Xlinker -rpath -Xlinker path/to/target/release`.

To run the tests of the package, run `bash swift/gate.sh` from the root of the repository.

## Example

```swift
import RiceMathSpectralCore

func show(_ values: [Double]) -> String {
    // Four decimals, with no use of the math library.
    "[" + values.map { String(Double(Int($0 * 10000 + ($0 < 0 ? -0.5 : 0.5))) / 10000 + 0.0) }
        .joined(separator: ", ") + "]"
}

do {
    let samples: [Double] = [1, 0, 2, 0, 3, 0, 4, 0]
    let spectrum = try fft(samples, .forward, .backward)
    print("fft:", show(spectrum))
    let p = try polar(re: 3, im: 4, varRe: 0.01, varIm: 0.01, covariance: 0)
    print("polar:", show([p.amplitude, p.amplitudeStdDev, p.phase, p.phaseStdDev]))
    let odd: [Double] = [1, 0, 2]
    _ = try fft(odd, .forward, .backward)
} catch let error as SpectralError {
    print("error:", error.kind, error.argument)
}
```

Output:

```text
fft: [10.0, 0.0, -2.0, 2.0, -2.0, 0.0, -2.0, -2.0]
polar: [5.0, 0.1, 0.9273, 0.02]
error: length x
```

The first line shows four complex samples, each as `re, im`. The result is the spectrum in the same form. Give an array a type (`[Double]` or `[Float]`) when you write it as a literal: the compiler cannot choose between the two forms.

## Arrays and uncertainty

A complex array holds `re, im` one after the other, so it has an even length. Use `[Double]` for 64-bit numbers and `[Float]` for 32-bit numbers. Every function has both forms, except `nextFastLen`. A multi-dimensional array is one array in C order, with a `shape`.

A function with `U` at the end takes `stdDev`: one standard uncertainty for each sample, or one for all samples, in the unit of the samples. A complex sample has one value for the real part and one for the imaginary part. The errors of two samples are independent.

The result of such a function is a struct that is `Sendable`:

- `ComplexU` has `values` (`re, im` pairs) and `variance` (for each value: the variance of the real part, the variance of the imaginary part, and the covariance).
- `RealU` has `values` and `stdDev` (the standard deviation of each value).

To read a result with a standard deviation, take the value and its standard deviation at the same index. For a real value `i`, use `values[i]` and `stdDev[i]`. For a complex value `i`, use `values[2 * i]` and `values[2 * i + 1]`, and `variance[3 * i]`, `variance[3 * i + 1]` and `variance[3 * i + 2]`. The standard deviation of a real part is the square root of its variance. `polar` gives the amplitude and the phase with their standard deviations; see the note below the table.

## Errors

A bad input makes the function throw `SpectralError`. The program does not stop. The error has `kind` (`.invalidInput`, `.length`, `.overflow`, `.nullPointer` or `.internalFault`), `argument` (the name of the argument) and `reason` (a short text).

```swift
do {
    let x: [Double] = [1, 0, 2, 0]
    _ = try fftU(x, stdDev: [-1.0, -1.0], .forward, .backward)
} catch let error as SpectralError {
    print(error.kind, error.argument, error.reason)
}
```

Read the error in this way: the kind tells what is wrong, the argument tells where, and the reason tells why. The example above gives the kind `invalidInput` and the argument `std_dev`, because a standard uncertainty must not be negative.

## Functions

Choices are enums: `Direction` (`.forward`, `.inverse`), `Norm` (`.backward`, `.ortho`, `.forward`), `Kind` (`.dct1` to `.dct8`, `.dst1` to `.dst8`), `Order` (`.natural`, `.sequency`) and `Axis` (`.none`, `.fft`, `.ifft`, or `.real(Kind)`). All functions are global, and are safe to call from several threads. Samples are in any unit; the result has the same unit. A function that has a `Double` form has a `Float` form on the same line.

| Function | Inputs | Result |
|---|---|---|
| `dftDirect`, `dftDirectU` | complex `x`, `direction`, `norm` | the direct sum, any length: complex array of the same length, in the unit of `x` |
| `fft`, `fftU` | complex `x`, `direction`, `norm` | the fast transform, any length: complex array of the same length, in the unit of `x` |
| `rfft`, `rfftU` | real `x`, `norm` | `n / 2 + 1` complex values, in the unit of `x` |
| `irfft`, `irfftU` | `n / 2 + 1` complex values, `norm`, `n` | `n` real values, in the unit of `x` |
| `realTransform`, `realTransformU` | real `x`, `kind`, `norm` | cosine or sine transform: real array of the same length, in the unit of `x` |
| `inverseRealTransform` | real `x`, `kind`, `norm` | the inverse cosine or sine transform, in the unit of `x` |
| `fftn`, `fftnU` | complex `x`, `shape`, `axes`, `direction`, `norm` | transform over some axes: complex array of the same shape, in the unit of `x` |
| `rfftn`, `rfftnU` | real `x`, `shape`, `axes`, `norm` | the half spectrum as `re, im` pairs. The last of `axes` has `n / 2 + 1` bins. |
| `irfftn`, `irfftnU` | half spectrum `x`, `shape` of the real result, `axes`, `norm` | the real values, in the unit of `x` |
| `transformAxes`, `transformAxesU` | complex `x`, `shape`, `kinds` (one `Axis` for each dimension), `norm` | a different transform on each axis, in the unit of `x` |
| `fftBatch`, `fftBatchU` | complex `x`, `offsets`, `direction`, `norm` | rows of unequal length (a `batch` call); row i is the complex values `offsets[i]` to `offsets[i + 1]`; the result has the unit of `x` |
| `hartley`, `inverseHartley`, `hartleyU` | real `x`, `norm` | the real Hartley transform and its inverse, in the unit of `x`. `hartleyU` gives `RealU`. |
| `mdct`, `imdct` | `x`, `window` | `n / 2` coefficients for `n` samples, or `2n` windowed samples for `imdct`, in the unit of `x`. The window is the caller's. |
| `walshHadamard`, `inverseWalshHadamard` | real `x` of power-of-two length, `order`, `norm` | the Walsh-Hadamard transform in natural or sequency order, in the unit of `x` |
| `fftfreq` | `n`, `spacing` | `n` frequencies in 1 / (unit of `spacing`) |
| `rfftfreq` | `n`, `spacing` | `n / 2 + 1` frequencies in 1 / (unit of `spacing`) |
| `fftshift`, `ifftshift` | complex `x`, `shape`, `axes` | a shifted copy of `x`, in the unit of `x` |
| `polar` | `re`, `im`, `varRe`, `varIm`, `covariance` | `Polar` with `amplitude` (unit of `re`), `phase` (radians) and their standard deviations `amplitudeStdDev` and `phaseStdDev` |
| `nextFastLen` | `n` | the next length at or above `n` that is a product of 2, 3 and 5 |

The note for `polar`: it gives the amplitude and the phase with standard deviations from the first derivative. It throws for a value that is zero. The standard deviation is the square root of the variance of the input, so give the variances (the squares), not the standard deviations.

The real transforms use the unnormalised form of `scipy.fft`.

### Functions with no Swift function

These C functions have no Swift function. Each Swift function sizes its own buffers, so the caller needs no scratch size. The same list, with the reasons, is in `swift/not-in-this-package.tsv`:

- `fft_scratch_len`
- `real_scratch_len`
- `fftn_scratch_len`
- `rfftn_scratch_len`
- `irfftn_scratch_len`
- `transform_axes_scratch_len`
- `fft_batch_scratch_len`

## Release notes

The first release has every function of the C library, for Swift 6 on Linux.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

The forms of this language come with its own task: `rfft_ratio`, `rfft_i64`, `rfftn_ratio`, `rfftn_i64`.
