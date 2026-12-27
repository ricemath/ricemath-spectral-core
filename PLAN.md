# PLAN: ricemath-spectral-core

Status: implemented. The Rust surface holds the Fourier, real, N-d, mixed-axes, batch, Hartley, MDCT and Walsh-Hadamard transforms with their `_u` forms, and the bindings for C, Go, wasm, Python and the other languages are in the repository. The function list below is the list of the public surface. Later rows only fix gaps. The crate is published as 0.1.0.

Discrete Fourier, cosine and sine transforms for f32 and f64 with numpy conventions: any length, any choice of axes, a different transform on each axis, batches of unequal length and exact output uncertainties. no_std, no allocation, bit-identical on every platform through libm.

## Functions

- `dft`: Direction, Norm, dft_direct(x, direction, norm, out), dft_direct_u(x, std_dev, direction, norm, out, variance) (seed)
- `uncertainty`: ComplexVariance, Polar, polar(value, variance) (seed)
- `fourier`: fft_scratch_len(n), fft(x, direction, norm, out, scratch), rfft(x: &[T], norm, out, scratch), irfft(x, norm, out: &mut [T], scratch), fft_u, rfft_u, irfft_u, next_fast_len(n) (the next product of 2, 3 and 5)
- `cosine`: RealKind { Dct1..Dct4, Dst1..Dst4 }, real_transform(x: &[T], kind, norm, out: &mut [T], scratch), inverse_real_transform, real_transform_u (std_dev in, std_dev out)
- `axes`: fftn(x, shape: &[usize], axes: &[usize], direction, norm, out, scratch), fftn_u, fftfreq(spacing, out), rfftfreq(spacing, out), fftshift(x, shape, axes), ifftshift
- `trig`: WalshOrder { Natural, Sequency }, hartley(x, norm, out), inverse_hartley, hartley_u(x, std_dev, norm, out, std_out), mdct(x, window, out), imdct, walsh_hadamard(x, order, norm, out), inverse_walsh_hadamard
- `mixed`: AxisKind { None, Fourier(Direction), Real(RealKind) }, transform_axes(x, shape, kinds, norm, out, scratch), transform_axes_u, fft_batch(x, offsets: &[usize], direction, norm, out, scratch) (row i is x[offsets[i]..offsets[i + 1]]), fft_batch_u

Signatures are the short form: a function that can fail gives `Result<_, Error>`, `out` and `work` or
`scratch` are slices of the caller, and a float function is generic over the sealed trait `Float`.

## Scope inventory against the local upstream

The local numpy 2.3.5 and scipy 1.16.3 `__all__` lists were compared with the public surface. Excluded by decision, with no API added to match the upstream list: `hfft`, `ihfft`, `fht`, `ifht` and `prev_fast_len`. Reason: they are outside the transform set above (Hermitian-input FFT, fast Hankel transform and the previous fast length); a later owner row can add them. Each supported function has an error mapping in its binding page (`docs/go.md`, `docs/c-api.md`, `wasm/js/README.md`, `python/README.md`).

## Limits of the scope

`rustfft`, `realfft` and `rustdct` already serve plain fast FFT in Rust, and this library does not try to be faster. It is for the DCT and DST of types I to IV, real transforms, N-d and mixed axes, batches of unequal length, numpy conventions, the same bits everywhere, and uncertainties. No threads, no dependency on `ndarray`: data is a slice with a shape. No backend for `scipy.fft` in 0.1.

## Design

- `no_std` with no allocation: the caller gives each buffer. No `unsafe`. Dependency: `libm` for each elementary function, so results have the same bits on every platform.
- An error names the argument and the rule. A function that returns an error leaves `out` unchanged where
  that costs nothing, and its doc comment says so.
- No function panics for any input. Integer results that do not fit give `Error::Overflow`.

## Uncertainty

Uncertainty parameters (the same rule in every ricemath transform library):
- Each function `f` that takes measured samples gets a second function `f_u` in Rust, C, Go and other languages with no optional arguments. In Python, JavaScript, R, MATLAB and Perl the function `f` takes the optional argument `std_dev` (JavaScript `stdDev`) and then also returns the uncertainty of each output.
- `std_dev` holds one standard uncertainty for each sample, in the unit of the sample, or one value for all samples. Each value is finite and not negative; otherwise an input error names `std_dev`. For complex samples there is one value for the real part and one for the imaginary part. The errors of two samples are independent; the documents say so.
- For a complex output y the result is three numbers for each output: the variance of Re y, the variance of Im y, and their covariance. For a real output it is the standard uncertainty. A helper gives the standard uncertainty of the amplitude and the phase from the three numbers; at an output that is zero within its uncertainty it returns an error or a flag, not a number.
- For a linear transform y = A x these variances are exact, not an approximation: var(y_k) = sum over j of (A_kj std_dev_j)^2. Where a fast method exists (the squares of a Fourier kernel are a transform at twice the frequency), use it, and test it against the direct sum. For a function that is not linear use the first derivative, say so in the document, and test the result against a Monte Carlo run with a fixed seed.
- The value part of `f_u` has the same bits as `f`. A `std_dev` of zeros gives an uncertainty of zero.

## Conventions and measurements

Measure and report in docs/, not as a pass condition: the time against numpy for lengths 1024, 1000 and 1009. The plan of 2026-11-21 asked for less than 5% above rustfft; that target came from a layer over rustfft and does not apply here.

## Fixtures

`tests/fixtures/values.tsv` has the columns function, args, error, value, scale. Arguments have a semicolon
between them, list items a comma, and lists of lists a vertical bar. The generator sums each definition with mpmath at 40 digits. The real transforms have the unnormalised form of `scipy.fft`.

## Rows

1. `SPECTRALCORE-FOURIER-ANY-LENGTH`: complex and real Fourier transforms of any length with uncertainties
2. `SPECTRALCORE-COSINE-AND-SINE`: the DCT and DST of types I to IV with uncertainties
3. `SPECTRALCORE-AXES-AND-FREQUENCIES`: transforms along chosen axes of an N-d array, and frequency lists
4. `SPECTRALCORE-MIXED-AXES-AND-BATCHES`: a different transform on each axis, and batches of rows of unequal length
5. The C library in `capi/`, then the wasm package in `wasm/`, then the Python package in `python/`.
