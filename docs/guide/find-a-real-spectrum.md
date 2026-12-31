# Find a real spectrum

Use `rfft` to find the frequency bins of real samples.
It returns only the bins from zero frequency up.
Use `fft` when the samples have imaginary parts.

## Rust example

The samples and bins have units of volts (V).
The assertions give the result.

```rust
use ricemath_spectral_core::{Complex, Norm, fft_scratch_len, rfft};
fn main() -> Result<(), ricemath_spectral_core::Error> {
    let x = [1.0_f64, 2.0, 3.0, 4.0]; // V
    let mut out = [Complex::ZERO; 3];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(x.len())];
    rfft(&x, Norm::Backward, &mut out, &mut scratch)?;
    assert_eq!(out[0], Complex::new(10.0, 0.0));
    assert!((out[1].re + 2.0).abs() < 1e-12);
    assert!((out[1].im - 2.0).abs() < 1e-12);
    assert_eq!(out[2], Complex::new(-2.0, 0.0));
    Ok(())
}
```

## Python example

Install `pyrmathspectralcore` as described in the [Python page](../../python/README.md).
Python allocates the buffers and uses double precision.

```python
from pyrmathspectralcore import rfft
out = rfft([1.0, 2.0, 3.0, 4.0], norm="backward")  # V
assert abs(out[0] - 10.0) < 1e-12
assert abs(out[1] - (-2.0 + 2.0j)) < 1e-12
assert abs(out[2] - (-2.0)) < 1e-12
```

## Inputs

| Name | Unit | Range | Outside the range |
| --- | --- | --- | --- |
| `x` | V | Finite; 1 to 2^32 - 1 samples | Length or input error |
| `norm` | None | Backward, forward, or ortho | Python rejects other names |
| `out` | V | Exactly `x.len() / 2 + 1` bins | Length error |
| `scratch` | None | At least `fft_scratch_len(x.len())` complex items | Length error |

## Errors and pitfalls

Use the error's argument name to fix the input or buffer length.
Rescale very large samples if the result exceeds the float range.
After a numerical overflow, discard the output.
The zero bin has no imaginary part.
For an even sample count, the last bin has no imaginary part either.
`Norm::Backward` leaves this forward transform unscaled.
These bins are not a power density in V squared per Hz.
Rust also accepts `f32`; allow for its lower precision in comparisons.
The example's comparison tolerance applies to its `f64` values only.
The rules are in [the specification](../../spec/rfft.yaml).

## Related pages

See [frequency labels](label-frequency-bins.md), [the inverse](recover-real-samples.md),
[uncertainty](numbers-with-an-uncertainty.md), and [all functions](../pages/functions.md).
