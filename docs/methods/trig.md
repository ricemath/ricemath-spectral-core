# Methods: src/trig.rs

## hartley

Calculates `y[k] = s * sum_j x[j] (cos(2 pi j k / n) + sin(2 pi j k / n))` by the defining sum: two loops, `n^2` terms, with `j k` reduced modulo `n` before the angle. The scale `s` is 1 (backward norm), `1/n` (forward norm) or `1/sqrt(n)` (ortho). Errors: `x` empty or not finite; `out` of another length. This is a definition.

## inverse_hartley

The same sum with the scale of the other direction: `1/n` for backward norm, 1 for forward norm, `1/sqrt(n)` for ortho. Errors as `hartley`. This is a definition.

## mdct

Calculates `X[k] = sum_{n=0}^{2N-1} window[n] x[n] cos(pi/N (n + 1/2 + N/2)(k + 1/2))` for `k = 0 .. N-1`, from a block of `2N` samples, by the defining sum. With a window with `w[n]^2 + w[n+N]^2 = 1` the overlapped blocks of `imdct` add up to the signal. Errors: `x` of zero or odd length, `window` or `out` of a wrong length, non-finite values. This is a definition.

## imdct

Calculates `y[n] = 2/N * window[n] * sum_{k=0}^{N-1} X[k] cos(pi/N (n + 1/2 + N/2)(k + 1/2))` for `n = 0 .. 2N-1`, by the defining sum. Add the blocks with an overlap of `N` samples. Errors as `mdct`. This is a definition.

## walsh_hadamard

Calculates `y[k] = s * sum_j (-1)^popcount(j & k) x[j]` for a length that is a power of two. Steps: in-place butterflies with step `h` doubling each time (`n log n` work), then, for sequency order, a permutation of the output by cycles (bit reversal of the Gray code of the index), then the scale `s` (1, `1/n` for forward norm, `1/sqrt(n)` for ortho). Errors: `x` empty, not finite, or of a length that is not a power of two. This is a definition.

## inverse_walsh_hadamard

The same butterflies with the scale of the other direction, and the inverse permutation for sequency order. Errors as `walsh_hadamard`. This is a definition.
