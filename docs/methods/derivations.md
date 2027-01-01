# Local derivations

These derivations use the finite defining sums. They do not summarize
the named papers. For Cooley and Tukey 1965, Bluestein 1970 and Makhoul
1980: nobody read the paper here. Their bibliography entries stay unread.

## Radix decomposition

Let W(N) = exp(-2 pi i/N). Write N = r m, j = r q + a,
and k = b + m c. Substitute in sum_j x[j] W(N)^(j k).
The exponent splits into q b/m, a b/N and a c/r. The term q c
is an integer, so its exponential is one. First compute the m-point
sums for each a. Multiply by W(N)^(a b), then compute r-point sums.
This only reorders a finite sum. Reverse the sign for the inverse.
Apply the chosen norm once for the complete transform. Each radix step
reduces m. The code uses r in {2, 3, 5}.

## Chirp convolution

The identity 2 j k = j^2 + k^2 - (j-k)^2 gives
exp(-2 pi i j k/N) = exp(-pi i j^2/N) exp(-pi i k^2/N)
exp(pi i (j-k)^2/N). Multiply x[j] by the first factor.
Convolve with exp(pi i t^2/N) for -(N-1) <= t <= N-1.
Multiply the result at k by exp(-pi i k^2/N).
A circular convolution of length M >= 2N-1 gives these samples
when unused terms are zero and negative t is placed at M+t.
Compute convolution by two forward transforms, a pointwise product
and an inverse transform with scale 1/M. The geometric sum of
W(M)^(k a) over k is M if M divides a, and zero otherwise.
Expansion of that sum proves the convolution rule.

Proof: `tests/sverif.rs::fourier_regimes_agree_with_direct_sums` compares
smooth and prime lengths against the definition.
`fresh_dft_and_fft_points_agree_with_the_oracle` uses independent
high-precision sums for both directions and all norms.

## Cosine and sine embedding

For real x[j], the real and imaginary parts of x[j] exp(-i theta)
are x[j] cos(theta) and -x[j] sin(theta).
For theta = pi (j+a)(k+b)/d, split the phase into pi j k/d,
pi j b/d, pi a k/d and pi a b/d. A complex transform of length
2d supplies the first factor. Input and output rotations supply
the other factors. Take twice the real part for cosine or minus
twice the imaginary part for sine. Endpoint terms of types I and III
have weight one in place of two. Apply the endpoint weights of
`spec/real_transform.yaml` before and after an orthogonal sum.
Types II and III exchange under inversion. The other types are
their own inverse up to the norm factor.

Proof: `tests/sverif.rs::real_ortho_and_uncertainties_match_definition_sums`
uses independent endpoint-weighted coefficients for eight kinds,
three norms and four lengths. The fresh real-transform replay uses
high-precision sums without the complex embedding.

## Tensor and mixed axes

An axis operation changes only one coordinate. Its matrix is the
identity on every other coordinate. Expand successive axis sums:
their coefficients multiply. All sums are finite, so their order
can be exchanged. This proves the tensor and mixed-axis rules.
Real inputs have conjugate Fourier pairs. Keeping one member gives
the half spectrum. Inversion counts each interior bin twice through
its real part. DC and the even-length end bin count once.
For independent sample errors, cross-sample covariance is zero.
Thus var(y[k]) = sum_j A[k,j]^2 sigma[j]^2. For complex coefficients,
apply this to the real and imaginary parts; multiply their
coefficients for covariance.

Proof: `tests/sverif.rs::multidimensional_fourier_matches_definition`
and `uncertainty_pairs_match_basis_sums_and_plain_value_bits` check
product sums, half-spectrum weights and exact value bits.

## Polar derivatives

For z = (x,y), let A = sqrt(x^2+y^2) and phi = atan2(y,x).
Their gradients are (x/A,y/A) and (-y/A^2,x/A^2).
For covariance matrix V, first-order variance is g transpose V g.
Hence var(A) = (x^2 Vxx + 2xy Vxy + y^2 Vyy)/A^2 and
var(phi) = (y^2 Vxx - 2xy Vxy + x^2 Vyy)/A^4.
Standard uncertainties are their nonnegative square roots.
These formulas require A > 0. The API rejects a value zero within
its uncertainty, where this linear approximation is unreliable.

Proof: `tests/sverif.rs::fresh_polar_points_agree_with_the_oracle`
uses high-precision numerical derivatives. `polar_sampling_remainder`
checks the first-order remainder and states its radius of validity.
