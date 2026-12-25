# Bibliography

Each work, the functions that use it and its read state. A work that nobody read has the state "not read"; its functions stay in the gap list unless a full derivation closes them.

## bluestein1970

Bluestein, L. I. (1970). A linear filtering approach to the computation of the discrete Fourier transform.

Publication data checked: no.

Read state: not read.

Functions: `fft`.

## cooley1965

Cooley, J. W.; Tukey, J. W. (1965). An algorithm for the machine calculation of complex Fourier series. Mathematics of Computation 19(90), 297-301. doi:10.1090/s0025-5718-1965-0178586-1.

Publication data checked: Crossref register, 2026-12-25 (publication data only).

Read state: not read.

Functions: `fft`.

## makhoul1980

Makhoul, J. (1980). A fast cosine transform in one and two dimensions.

Publication data checked: no.

Read state: not read.

Functions: `real_transform`.

## numpy-fft

NumPy developers (2026). numpy.fft documentation (conventions). NumPy.

Publication data checked: no.

Read state: not read.

Functions: `fft`, `fftfreq`, `fftn`, `fftshift`, `ifftshift`, `irfft`, `irfftn`, `rfft`, `rfftfreq`, `rfftn`.

## scipy-fft

SciPy developers (2026). scipy.fft documentation (conventions). SciPy.

Publication data checked: no.

Read state: not read.

Functions: `real_transform`.

## Gaps

A function in this list does not yet show a source that was read.

- `fft`: only a paper that nobody read here (cooley1965, bluestein1970); no derivation
- `fft_batch`: no source named; the method section is not a full derivation
- `fft_batch_u`: same-as fft_batch, which is not complete
- `fft_u`: same-as fft, which is not complete
- `fftn`: only the numpy documentation, not read
- `fftn_u`: same-as fftn, which is not complete
- `inverse_real_transform`: same-as real_transform, which is not complete
- `irfft`: only the numpy documentation, not read
- `irfft_u`: same-as irfft, which is not complete
- `irfftn`: only the numpy documentation, not read
- `irfftn_u`: same-as irfftn, which is not complete
- `polar`: no source named; the first-order propagation is not derived here
- `real_transform`: only the scipy documentation and makhoul1980, not read; no derivation
- `real_transform_u`: same-as real_transform, which is not complete
- `rfft`: only the numpy documentation, not read
- `rfft_u`: same-as rfft, which is not complete
- `rfftn`: only the numpy documentation, not read
- `rfftn_u`: same-as rfftn, which is not complete
- `transform_axes`: no source named; the method section is not a full derivation
- `transform_axes_u`: same-as transform_axes, which is not complete
