# Guides

- [Find a real spectrum](find-a-real-spectrum.md): transform real samples into frequency bins.
- [Recover real samples](recover-real-samples.md): turn real-spectrum bins back into samples.
- [Label frequency bins](label-frequency-bins.md): put frequencies beside spectrum values.
- [Compute a cosine transform](compute-a-cosine-transform.md): choose a DCT and its inverse.
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): carry sample uncertainty into results.

## Which function do I need?

| Question or other name | Function | Guide |
| --- | --- | --- |
| How do I find frequencies in sensor readings? Real FFT? | `rfft` | [Real spectrum](find-a-real-spectrum.md) |
| How do I undo a real FFT? Inverse real DFT? | `irfft` | [Recover samples](recover-real-samples.md) |
| What is the frequency of each bin? Frequency axis? | `rfftfreq`, `fftfreq` | [Frequency labels](label-frequency-bins.md) |
| How do I get cosine or sine coefficients? DCT or DST? | `real_transform` | [Cosine transform](compute-a-cosine-transform.md) |
| How do I track measurement error? Standard uncertainty? | `rfft_u`, other `_u` forms | [Uncertainty](numbers-with-an-uncertainty.md) |

For complex samples, several axes, or unequal rows, see [all functions](../pages/functions.md).
The new task guides contain executable Rust and Python assertions for their results.
The gate checks them with [the example test](../../tests/doc_examples.rs).
