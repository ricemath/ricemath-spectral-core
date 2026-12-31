# Compute a cosine transform

Use `real_transform` with `RealKind::Dct2` for a type II cosine transform.
Use `inverse_real_transform` with the same kind and norm to recover the samples.
Select a sine transform with a `Dst` kind.

## Rust example

The samples and coefficients have units of volts (V).

```rust
use ricemath_spectral_core::{Complex, Norm, RealKind, real_scratch_len,
    real_transform, inverse_real_transform};
fn main() -> Result<(), ricemath_spectral_core::Error> {
    let x = [1.0_f64, 1.0]; // V
    let kind = RealKind::Dct2;
    let mut out = [0.0; 2];
    let mut back = [0.0; 2];
    let mut scratch = vec![Complex::ZERO; real_scratch_len(x.len(), kind)];
    real_transform(&x, kind, Norm::Backward, &mut out, &mut scratch)?;
    assert!((out[0] - 4.0).abs() < 1e-12); // V
    assert!(out[1].abs() < 1e-12);
    inverse_real_transform(&out, kind, Norm::Backward, &mut back, &mut scratch)?;
    assert!(back.iter().all(|v| (v - 1.0).abs() < 1e-12));
    Ok(())
}
```

## Python example

```python
from pyrmathspectralcore import real_transform, inverse_real_transform
out = real_transform([1.0, 1.0], "dct2", norm="backward")  # V
assert abs(out[0] - 4.0) < 1e-12
assert abs(out[1]) < 1e-12
back = inverse_real_transform(out, "dct2", norm="backward")
assert len(back) == 2 and all(abs(v - 1.0) < 1e-12 for v in back)
```

## Inputs

| Name | Unit | Range | Outside the range |
| --- | --- | --- | --- |
| `x` | V | Finite; nonempty; DCT-I needs at least two samples | Length or input error |
| `kind` | None | A `RealKind`; Python uses lower-case names | Python rejects unknown names |
| `norm` | None | Backward, forward, or ortho | Python rejects other names |
| `out` | V | Exactly `x.len()` items | Length error |
| `scratch` | None | At least `real_scratch_len(x.len(), kind)` items | Length error |

## Errors and pitfalls

Fix the argument named by the error.
The internal Fourier length must fit in 32 bits.
Size arithmetic that does not fit gives an overflow error.
Rescale values after a numerical overflow and discard that output.
A second forward DCT-II is not its inverse.
Keep the kind and norm when you call the inverse helper.
The type number selects a different endpoint rule.
Use `Norm::Ortho` when you need the orthonormal convention.
Rust `f32` needs a tolerance that allows for lower precision.
The example uses `f64`; its tolerance is not an accuracy guarantee.
The rules are in [the specification](../../spec/real_transform.yaml).

## Related pages

See [uncertainty](numbers-with-an-uncertainty.md), [all functions](../pages/functions.md),
and [Python setup](../../python/README.md).
