# Label frequency bins

Use `rfftfreq` to label the bins of `rfft`.
Give the original sample count and the time between samples.
Use `fftfreq` for the full spectrum from `fft`.

## Rust example

The sample spacing is in seconds (s).
The result is in cycles per second, or hertz (Hz).

```rust
use ricemath_spectral_core::{fftfreq, rfftfreq};
fn main() -> Result<(), ricemath_spectral_core::Error> {
    let mut real_bins = [0.0_f64; 3];
    let mut full_bins = [0.0_f64; 4];
    rfftfreq(4, 0.5, &mut real_bins)?; // spacing: s
    fftfreq(0.5, &mut full_bins)?;
    assert_eq!(real_bins, [0.0, 0.5, 1.0]); // Hz
    assert_eq!(full_bins, [0.0, 0.5, -1.0, -0.5]); // Hz
    Ok(())
}
```

## Python example

```python
from pyrmathspectralcore import fftfreq, rfftfreq
assert rfftfreq(4, spacing=0.5) == [0.0, 0.5, 1.0]  # Hz
assert fftfreq(4, spacing=0.5) == [0.0, 0.5, -1.0, -0.5]  # Hz
```

## Inputs

| Name | Unit | Range | Outside the range |
| --- | --- | --- | --- |
| `n` | Count | 1 to 2^32 - 1 | Length error |
| `spacing` | s | Finite and nonzero | Input error |
| `out` for `rfftfreq` | Hz | Exactly `n / 2 + 1` items | Length error |
| `out` for `fftfreq` | Hz | Exactly `n` items; its length defines `n` in Rust | Length error for invalid count |

## Errors and pitfalls

Fix `spacing` if the error names it.
Use time per sample, not samples per second.
A negative spacing is accepted and reverses the frequency signs.
The full spectrum puts negative frequencies after positive frequencies.
For even `n`, `fftfreq` labels the middle bin with a negative frequency.
`rfftfreq` labels that bin with a positive frequency.
An odd count has no bin at half the sampling rate.
Use `fftshift` to center a full spectrum and its labels together.
For Rust `f32`, extreme spacing can make the scale overflow or underflow.
Keep the product of count and spacing representable.
The rules are in the [real-bin](../../spec/rfftfreq.yaml)
and [full-bin](../../spec/fftfreq.yaml) specifications.

## Related pages

See [real spectra](find-a-real-spectrum.md), [the inverse](recover-real-samples.md),
and [all functions](../pages/functions.md).
