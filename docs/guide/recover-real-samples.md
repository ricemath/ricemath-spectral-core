# Recover real samples

Use `irfft` to recover real samples from the bins of `rfft`.
Keep the original sample count and the same normalization.
Rust takes the sample count from the output buffer.
Python takes it from `n`.

## Rust example

The bins and recovered samples have units of volts (V).

```rust
use ricemath_spectral_core::{Complex, Norm, fft_scratch_len, irfft};
fn main() -> Result<(), ricemath_spectral_core::Error> {
    let bins = [Complex::new(10.0_f64, 0.0),
                Complex::new(-2.0, 2.0), Complex::new(-2.0, 0.0)]; // V
    let mut out = [0.0; 4];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(out.len())];
    irfft(&bins, Norm::Backward, &mut out, &mut scratch)?;
    assert_eq!(out, [1.0, 2.0, 3.0, 4.0]); // V
    Ok(())
}
```

## Python example

```python
from pyrmathspectralcore import irfft
out = irfft([10.0, -2.0 + 2.0j, -2.0], norm="backward", n=4)  # V
assert all(abs(a - b) < 1e-12 for a, b in zip(out, [1.0, 2.0, 3.0, 4.0]))
assert len(out) == 4
```

## Inputs

| Name | Unit | Range | Outside the range |
| --- | --- | --- | --- |
| `out` / Python `n` | V / count | 1 to 2^32 - 1 samples | Length error |
| `bins` (`x`) | V | Finite; exactly `n / 2 + 1` bins | Input or length error |
| `norm` | None | Backward, forward, or ortho | Python rejects other names |
| `scratch` | None | At least `fft_scratch_len(n)` complex items | Length error |

## Errors and pitfalls

Fix the argument named in the error before you use the output.
Rescale the bins if the result exceeds the float range.
Discard the output after a numerical overflow.
One bin count can describe an odd or an even sample count.
Always pass `n` in Python when the original count is odd.
Python's default count is `2 * (len(bins) - 1)`.
Bin zero's imaginary part is ignored.
For even `n`, the last bin's imaginary part is also ignored.
All input parts must still be finite.
`Norm::Backward` divides the inverse by the sample count.
Rust `f32` results need comparisons that allow for lower precision.
The rules are in [the specification](../../spec/rfft.yaml).

## Related pages

See [the forward transform](find-a-real-spectrum.md), [frequency labels](label-frequency-bins.md),
[Python setup](../../python/README.md), and [all functions](../pages/functions.md).
