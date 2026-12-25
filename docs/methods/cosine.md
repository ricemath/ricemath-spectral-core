# Methods: src/cosine.rs

## real_scratch_len

Calculates the number of complex scratch items for the real transforms of `n` samples.

Equation: with `d = n - 1` for DCT-I, `d = n + 1` for DST-I and `d = n` for the other types, `L = 2 d`, and `scratch = 2 L + fft_scratch_len(L)`. The types V to VIII use no scratch, so the result is 0 for them. The sums saturate at `usize::MAX`; the transform functions reject invalid sample counts. This is a definition of the buffers used.

## real_transform

Calculates the cosine and sine transforms of types I to IV of real samples.

Equation: `y[k] = c * sum_j x[j] * 2 cos(pi (j + a)(k + b) / d)` (or `sin`), with `(a, b)` = (0,0), (1/2,0), (0,1/2), (1/2,1/2) for the cosine types I to IV and (1,1), (1/2,1), (1,1/2), (1/2,1/2) for the sine types I to IV. The scale `c` comes from `norm`. The `d` is the one of `real_scratch_len`.

Steps: the code puts the samples in a longer complex line, rotates the phase, calls the Fourier transform `fft` of length `L = 2 d`, and takes the real or imaginary part of the rotated result. The inverse exchanges types II and III; types I and IV invert themselves.

Range: n at least 1 (DCT-I at least 2), finite values, enough scratch. Source: makhoul1980 and the scipy documentation are named in `spec/real_transform.yaml` with `read: none`. The function is in the gap list.
