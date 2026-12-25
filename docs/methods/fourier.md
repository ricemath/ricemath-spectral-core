# Methods: src/fourier.rs

## fft_scratch_len

Calculates the scratch length of `fft`, `rfft`, `irfft` and the `_u` forms: `n` when `n` has only the prime factors 2, 3 and 5, and otherwise `n` plus four times the Bluestein length `m` (`m` = `bluestein_len(n)`). If `m` does not fit, the result is `usize::MAX`. The sum saturates. This is a definition of the buffers used.

## next_fast_len

Finds the least `m >= n` of the form `2^a 3^b 5^c`.

Steps: the code loops over powers of 5 and 3 (while below `n`), and for each product doubles it until it is at least `n`; it keeps the minimum. Overflow of a product ends that branch; if no candidate fits, the error is `Overflow`. `n = 0` gives `InvalidInput`. This is a definition.

## fft

Calculates the complex discrete Fourier transform of any length.

Equation: `out[k] = c * sum_j x[j] exp(-+2 pi i j k / N)`. Steps: a length with only the factors 2, 3 and 5 uses radix steps. Other lengths use Bluestein's method (a convolution by a chirp, done with a longer smooth-length transform). Values that grow beyond the float range give an error that names `x`.

Sources: cooley1965 and bluestein1970 and the numpy documentation are named in `spec/fft.yaml`, all with `read: none`. The Crossref check of 2026-12-25 proves the publication data of cooley1965 only. The function is in the gap list.

## rfft

Calculates the `N / 2 + 1` bins from frequency 0 up of a real signal, with the numpy conventions. The imaginary part of bin 0, and of bin N/2 for an even N, is 0. Source: the numpy documentation, `read: none`. In the gap list.

## irfft

The inverse of `rfft`: it takes `N / 2 + 1` bins and gives `N` real samples. The last bin of an even N counts once and its imaginary part is not used, nor is that of bin 0. Source: the numpy documentation, `read: none`. In the gap list.
