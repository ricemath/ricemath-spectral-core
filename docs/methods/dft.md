# Methods: src/dft.rs

## dft_direct

Calculates the discrete Fourier transform by its defining sum, the reference of the fast methods.

Equation: `out[k] = c * sum_{j=0}^{N-1} x[j] * exp(-+2 pi i j k / N)`, minus sign for the forward direction. The scale `c` is 1 (backward norm, forward direction), `1/N` (forward norm) or `1/sqrt(N)` (ortho); the inverse direction uses `1/N` for backward norm.

Steps: two loops, `N * N` terms. The product `j k` is reduced modulo `N` before the angle is formed. Range: N at least 1, finite input, `out` has N items. This is a definition.
