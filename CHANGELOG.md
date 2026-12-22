# Changelog

## Unreleased

- Cosine and sine types I to IV, their inverses and exact standard uncertainties.
- Transforms along chosen axes of an N-d array with exact uncertainties: `fftn`, `fftn_u`, `fftn_scratch_len`, `fftfreq`, `rfftfreq` (it takes `n`), `fftshift` and `ifftshift`.
- A different transform on each axis and batches of rows of unequal length, with exact uncertainties: `AxisKind`, `transform_axes`, `transform_axes_u`, `fft_batch`, `fft_batch_u` and their scratch length functions.

- Seed: `dft_direct`, `dft_direct_u`, `polar`, types `Complex`, `ComplexVariance`, `Direction` and `Norm`, the error type, the fixtures and the gate.
- Fourier transforms of any length: `fft`, `rfft`, `irfft`, their `_u` forms, `fft_scratch_len` and `next_fast_len`.
