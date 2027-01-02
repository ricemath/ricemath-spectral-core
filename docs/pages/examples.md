# ricemath-spectral-core: examples from daily work

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-core/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-core/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-core/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-core/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-core/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-core/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-core/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-core/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-core/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-core/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-core/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-core/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-core/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-spectral-core/blob/main/blood/README.md)

Each example is a complete program in the folder `examples/`. The gate runs each one and compares its output with the text on this page. Run one with `cargo run --example daily_tone`.

## Example 1: Find the tone in a vibration recording

A sensor on a machine gives 8 acceleration values in m/s^2, 8000 each second. [rfft](functions.md#rfft) finds the frequencies, and [rfftfreq](functions.md#rfftfreq) names the frequency of each bin in Hz. Each line shows the bin frequency and the size of its bin divided by the 8 samples. The mean of the samples is 0.5 m/s^2 (the line at 0 Hz). A steady tone at 2000 Hz shows as 0.500 m/s^2 (half of its amplitude of 1 m/s^2; the other half is the bin of the negative frequency).

File `examples/daily_tone.rs`:

```rust
//! Daily work 1: find the tone in a vibration recording.

use core::error::Error;
use ricemath_spectral_core::{Complex, Norm, fft_scratch_len, rfft, rfftfreq};
use std::io::Write as _;

fn main() -> Result<(), Box<dyn Error>> {
    // 8 acceleration samples in m/s^2, 8000 samples each second (spacing 0.000125 s).
    let x: [f64; 8] = [1.5, 0.5, -0.5, 0.5, 1.5, 0.5, -0.5, 0.5];
    let mut bins = [Complex::ZERO; 5];
    let mut freq = [0.0; 5];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(8)];
    rfft(&x, Norm::Backward, &mut bins, &mut scratch)?;
    rfftfreq(8, 0.000_125, &mut freq)?;
    let mut out = std::io::stdout().lock();
    for (f, b) in freq.iter().zip(&bins) {
        writeln!(out, "{f:5.0} Hz: {:.3} m/s^2", b.re.hypot(b.im) / 8.0)?;
    }
    Ok(())
}
```

Output:

```text
    0 Hz: 0.500 m/s^2
 1000 Hz: 0.000 m/s^2
 2000 Hz: 0.500 m/s^2
 3000 Hz: 0.000 m/s^2
 4000 Hz: 0.000 m/s^2
```

## Example 2: Put error bars on a measured spectrum

A meter gives 4 voltages in V, and each has a standard uncertainty of 0.1 V. [fft_u](functions.md#fft_u) gives the spectrum and the uncertainty of the real part and of the imaginary part of each bin. The bin at 0 Hz is the sum of 4 samples, so its uncertainty is 0.1 V times 2.

File `examples/daily_error_bars.rs`:

```rust
//! Daily work 2: put error bars on a measured spectrum.

use core::error::Error;
use ricemath_spectral_core::{Complex, ComplexVariance, Direction, Norm, fft_scratch_len, fft_u};
use std::io::Write as _;

fn main() -> Result<(), Box<dyn Error>> {
    // 4 voltage samples in V. Each one has a standard uncertainty of 0.1 V.
    let x = [1.0_f64, 2.0, 3.0, 4.0].map(|v| Complex::new(v, 0.0));
    let std_dev = [Complex::new(0.1_f64, 0.0); 4];
    let mut bins = [Complex::ZERO; 4];
    let mut variance = [ComplexVariance {
        re: 0.0,
        im: 0.0,
        covariance: 0.0,
    }; 4];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(4)];
    fft_u(
        &x,
        &std_dev,
        Direction::Forward,
        Norm::Backward,
        &mut bins,
        &mut variance,
        &mut scratch,
    )?;
    let mut out = std::io::stdout().lock();
    for (b, v) in bins.iter().zip(&variance) {
        writeln!(
            out,
            "re {:6.3} +- {:.3} V, im {:6.3} +- {:.3} V",
            b.re,
            v.re.sqrt(),
            b.im,
            v.im.sqrt()
        )?;
    }
    Ok(())
}
```

Output:

```text
re 10.000 +- 0.200 V, im  0.000 +- 0.000 V
re -2.000 +- 0.141 V, im  2.000 +- 0.141 V
re -2.000 +- 0.200 V, im  0.000 +- 0.000 V
re -2.000 +- 0.141 V, im -2.000 +- 0.141 V
```

## Example 3: Cosine transform of one row of image pixels

A row of 8 grey levels from an image goes through [real_transform](functions.md#real_transform) with the type II cosine transform and the `Ortho` norm, as in many image codecs. Coefficient 0 holds the mean level and the others hold the finer changes. Most of the energy is in the first few coefficients.

File `examples/daily_cosine.rs`:

```rust
//! Daily work 3: the cosine transform of one row of image pixels.

use core::error::Error;
use ricemath_spectral_core::{Complex, Norm, RealKind, real_scratch_len, real_transform};
use std::io::Write as _;

fn main() -> Result<(), Box<dyn Error>> {
    // 8 grey levels of one image row, from 0 (black) to 255 (white).
    let x = [52.0, 55.0, 61.0, 66.0, 70.0, 61.0, 64.0, 73.0];
    let mut coefficients = [0.0; 8];
    let mut scratch = vec![Complex::ZERO; real_scratch_len(8, RealKind::Dct2)];
    real_transform(
        &x,
        RealKind::Dct2,
        Norm::Ortho,
        &mut coefficients,
        &mut scratch,
    )?;
    let mut out = std::io::stdout().lock();
    for (k, c) in coefficients.iter().enumerate() {
        writeln!(out, "coefficient {k}: {c:8.2} grey levels")?;
    }
    Ok(())
}
```

Output:

```text
coefficient 0:   177.48 grey levels
coefficient 1:   -14.43 grey levels
coefficient 2:    -5.66 grey levels
coefficient 3:    -6.74 grey levels
coefficient 4:     7.07 grey levels
coefficient 5:    -3.08 grey levels
coefficient 6:    -0.72 grey levels
coefficient 7:     2.41 grey levels
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
