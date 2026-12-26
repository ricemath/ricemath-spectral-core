SVERIF definitions of done, written from the inputs only, 2026-12-26, base dc92633ca405ac0b6b576fe79b78fb9915480f4a

## Input limits

- Read: AGENTS.md, PLAN.md, PROVENANCE.md, every file of spec/ (header fields only), the `pub use` lines of src/lib.rs, `pub fn`/`pub enum` lines of src/, the C header capi/include/ricemath_spectral_core.h, the export names of wasm/ (Rust and wasm/js/index.d.ts), the exported names of go/ and go/cgo/, the `def` lines of python/pyrmathspectralcore/__init__.py.
- Not read: function bodies in src/, tests/, capi/tests/, go/*_test.go, python/*/tests/, tools/oracle/. No test was run. No network was used.
- UPSTREAM: PROVENANCE.md says that no upstream code is ported ("The code is written new from the mathematics"). The reference for conventions is numpy and scipy documentation. There is no upstream module with a list of public functions. Every "upstream function" check below uses numpy or scipy (route X) where it is installed. SKIPPED: no copy of numpy or scipy was read; the names come from PLAN.md and spec/ fields.
- The scope of 0.1 is in PLAN.md "Limits of the scope". PLAN.md "Functions" lists seven modules; src/lib.rs also exports `realn` (rfftn, irfftn) and `trig` (hartley, mdct, imdct, walsh_hadamard) that PLAN.md "Functions" does not list. They have spec files. D1.6 names them.
- Routes: O = the crate's oracle (tools/oracle/gen_fixtures.py, mpmath, 40 digits); X = numpy or scipy where available; P = property or rule test.
- Tolerances: the spec files give the rule in `validation`; SVERIF-2 reads the exact numbers in the spec and the tests. Where a spec gives none, SVERIF-2 reports that as a D7 finding.

## Statements

Column "Check" tells SVERIF-2 how to decide yes or no.

### D1 Scope complete

| id | Statement | Input | Check |
|---|---|---|---|
| D1.1 | Each function named in PLAN.md "Functions" exists as `pub` in src/ and is re-exported in src/lib.rs: dft_direct, dft_direct_u, polar, fft_scratch_len, fft, rfft, irfft, fft_u, rfft_u, irfft_u, next_fast_len, real_transform, inverse_real_transform, real_transform_u, fftn, fftn_u, fftfreq, rfftfreq, fftshift, ifftshift, transform_axes, transform_axes_u, fft_batch, fft_batch_u. | PLAN.md lines 9-17; src/lib.rs lines 28-46 | `grep -n 'pub use' src/lib.rs`; compare each name |
| D1.2 | Each type of PLAN.md exists: Complex, ComplexVariance, Polar, Direction, Norm, RealKind (Dct1..Dct4, Dst1..Dst4), AxisKind (None, Fourier(Direction), Real(RealKind)), Error, sealed trait Float. | PLAN.md lines 9-17 | `grep -n 'pub enum\|pub struct\|pub trait' src/*.rs`; check the variant lists |
| D1.3 | Every generic function in the scope works for f32 and f64: a call with `f32` and one with `f64` both compile. | PLAN.md line 7; spec `signatures` | write a 40-line scratch crate outside the repo (or a doc test) that calls each function with both types; it compiles |
| D1.4 | No `todo!`, `unimplemented!`, `unreachable!` used as a stub, or stub error remains in src/. | PLAN.md status line | `grep -rn 'todo!\|unimplemented!' src/ capi/ wasm/` gives no line |
| D1.5 | Every spec file has `status: implemented` (none `planned`). | spec/*.yaml field `status` | `grep -L 'status: implemented' spec/*.yaml` gives no file (18 files) |
| D1.6 | Each public function of src/lib.rs that PLAN.md "Functions" does not list has a spec file and a bibliography entry: rfftn, rfftn_u, irfftn, irfftn_u (spec rfftn, irfftn), hartley, hartley_u, inverse_hartley (hartley), mdct, imdct (mdct), walsh_hadamard, inverse_walsh_hadamard (walsh_hadamard), WalshOrder, and the `*_scratch_len` functions. A missing line in PLAN.md is a doc finding, not a code finding. | src/lib.rs lines 28-46; spec/; docs/bibliography/functions.toml | list `pub use` names; map each to a spec file and a toml entry |
| D1.7 | Each item PLAN.md puts outside 0.1 is absent from the public surface: threads, `ndarray` types, a `scipy.fft` backend. | PLAN.md "Limits of the scope" | `grep -n 'ndarray\|thread' Cargo.toml src/lib.rs` gives no public item |
| D1.8 | Each public function of the upstream reference (numpy.fft / scipy.fft) is in scope or in the PLAN.md not-in-0.1 list. The numpy.fft names are fft, ifft, rfft, irfft, hfft, ihfft, fft2, ifft2, fftn, ifftn, rfft2, irfft2, rfftn, irfftn, fftfreq, rfftfreq, fftshift, ifftshift; scipy.fft adds dct, idct, dst, idst, dctn, idctn, dstn, idstn, fht, ifht, hilbert-type helpers, next_fast_len, prev_fast_len, set_workers. Names in neither: hfft, ihfft, fft2 family (can be fftn calls), fht/ifht, prev_fast_len, ihfft, the `dctn/dstn` N-d names (covered by transform_axes). | PLAN.md "Limits of the scope"; PROVENANCE.md "Methods"; names from the spec `summary` fields | list each name and mark: in scope, excluded by PLAN.md, or in neither; the "neither" list goes to SVERIF-3. SKIPPED: the upstream list is from the spec fields and PLAN.md, not from a copy of the source |
| D1.9 | Each spec function name matches a public Rust name: for every `functions:` entry in spec/*.yaml, a `pub fn` of that name exists. | spec/*.yaml `functions`, `signatures` | script: extract names, `grep -rn "pub fn NAME" src/` |
| D1.10 | Each spec signature agrees with the Rust signature (argument order, `&[T]` or `&mut [T]`, `Result<_, Error>`). | spec/*.yaml `signatures`; PLAN.md "Signatures are the short form" | `grep -n 'pub fn' src/*.rs` and a read of the spec signature |
| D1.11 | The crate depends on `libm` only; `no_std`; no allocation; no `unsafe` in src/. | PLAN.md "Design"; AGENTS.md 1.3, 4.3 | `grep -n '^\[dependencies\]' -A5 Cargo.toml`; `grep -rn 'unsafe\|extern crate alloc\|Vec<\|Box<' src/` gives no line; `grep -n 'no_std' src/lib.rs` |
| D1.12 | The crate package name is `ricemath-spectral-core` and the version is 0.1.0. | PLAN.md line 3; task facts | `grep -n '^name\|^version' Cargo.toml` |

### D2 Formula correct

| id | Statement | Input | Check |
|---|---|---|---|
| D2.1 | dft_direct (f64, f32) agrees with `out[k] = c * sum x[n] e^(-+2 pi i n k/N)` for 20 new points: N in {1,2,3,5,7,8,12,17,31,64,100}, random complex x, 3 norms, 2 directions. | spec/dft_direct.yaml `formula` | fresh oracle points (route O, 40 digits); compare within the spec tolerance |
| D2.2 | fft agrees with the oracle for N in {1,2,4,6,9,15,16,25,27,30,49,64,97,101,127,1000,1009} and with numpy.fft.fft where numpy is installed; the Bluestein path (a prime factor above 5) is among them. | spec/fft.yaml `formula`; PLAN.md "Conventions" | routes O and X; new points |
| D2.3 | fft with Direction::Inverse and each Norm agrees with numpy `ifft`/`norm=` conventions. | PLAN.md line 7 "numpy conventions" | route X; 3 norms x 2 directions at 4 lengths |
| D2.4 | rfft gives N/2+1 bins, bin 0 imaginary part 0, bin N/2 imaginary part 0 for even N; agrees with numpy.fft.rfft. | spec/rfft.yaml `formula` | routes O, X; N in {1,2,3,8,9,100} |
| D2.5 | irfft agrees with numpy.fft.irfft for even and odd N; the imaginary parts of bin 0 and of bin N/2 (even N) are not used. | spec/rfft.yaml `formula` | route X; set those parts to a large value and check the output does not change |
| D2.6 | fft_u, rfft_u, irfft_u: the variance equals `sum (A_kj std_dev_j)^2` computed by the direct sum, for new points. | spec/fft.yaml `formula`; PLAN.md "Uncertainty" | oracle sums of the squared kernel; compare to the fast method |
| D2.7 | The value part of each `_u` function has the same bits as the plain function (`dft_direct_u` vs `dft_direct`, `fft_u` vs `fft`, `rfft_u`, `irfft_u`, `real_transform_u`, `fftn_u`, `rfftn_u`, `irfftn_u`, `transform_axes_u`, `fft_batch_u`, `hartley_u`). | PLAN.md "Uncertainty" last line | property: `to_bits` equal on 10 new random inputs for each of the 11 pairs |
| D2.8 | A `std_dev` of all zeros gives a variance of exactly 0 for each `_u` function. | PLAN.md "Uncertainty" last line | property on each of the 11 `_u` functions |
| D2.9 | The 8 real transforms DCT I-IV and DST I-IV agree with the kernel `2*cos/sin(pi*(j+a)*(k+b)/d)` of the spec and with scipy.fft.dct/dst types 1-4 (norm=None, unnormalised). | spec/real_transform.yaml `formula` | routes O, X; n in {2,3,5,8,13,16}; DCT-I from n=2 |
| D2.10 | real_transform with Norm::Ortho agrees with scipy `norm="ortho"` for the 8 kinds. | spec/real_transform.yaml; PLAN.md "Fixtures" | route X; note scipy ortho scaling of the end samples for types I and III; if scipy is absent, route O with the spec scale |
| D2.11 | inverse_real_transform undoes real_transform for each of the 8 kinds and 3 norms (types II and III are exchanged, I and IV are self-inverse up to scale as the spec says). | spec/real_transform.yaml `formula` (Inverse) | round trip on 10 new inputs per kind |
| D2.12 | real_transform_u gives the exact variance (std_dev in, std_dev out) of the linear map. | spec/real_transform.yaml | oracle direct sum, route O |
| D2.13 | fftn with several axes, in any order, agrees with numpy.fft.fftn on shapes (3,4), (2,3,5), (4,1,6), with axes subsets and permuted axes. | spec/fftn.yaml `formula` | route X; shapes not in tests/fixtures/ |
| D2.14 | fftn with no axes returns a copy of x. | spec/fftn.yaml `formula` | property |
| D2.15 | rfftn and irfftn agree with numpy.fft.rfftn / irfftn: the last of `axes` is the real axis, its length becomes n/2+1. | spec/rfftn.yaml, spec/irfftn.yaml | route X; shapes (4,5), (3,4,6), (2,7) |
| D2.16 | rfftn_u and irfftn_u variances agree with the direct sum, including the weight 2 of a real-axis bin that is not 0 or n/2. | spec/irfftn.yaml `formula` | route O on new shapes |
| D2.17 | fftfreq and rfftfreq agree with numpy.fft.fftfreq / rfftfreq for n in 1..20 and spacing in {1, 0.1, 2.5}. | spec/fftfreq.yaml, spec/rfftfreq.yaml | route X; compare bits or within 1 ulp as the spec says |
| D2.18 | fftshift and ifftshift agree with numpy for even and odd lengths, with one axis and all axes; they do no arithmetic (bits unchanged). | spec/fftshift.yaml `formula` | route X; `to_bits` of each item is a permutation of the input |
| D2.19 | transform_axes with one AxisKind per axis agrees with the separate one-axis transforms applied in turn (Fourier axes by fft, real axes by real_transform on the real and imaginary part one by one, None unchanged). | spec/transform_axes.yaml `formula` | oracle product kernel, route O; shapes (3,4), (2,3,4) with kinds mixed |
| D2.20 | transform_axes_u variance equals the product-kernel direct sum. | spec/transform_axes.yaml | route O |
| D2.21 | fft_batch row i has the same bits as fft on x[offsets[i]..offsets[i+1]], with the length of that row for norm; an empty row gives an empty row; fft_batch_u likewise for fft_u. | spec/fft_batch.yaml `formula` | property with 5 rows of unequal length including an empty one; `to_bits` equal |
| D2.22 | next_fast_len(n) is the least m >= n with m = 2^a 3^b 5^c, for n in 1..2000. | spec/next_fast_len.yaml `formula` | independent loop in a scratch script |
| D2.23 | hartley agrees with `sum x[j] (cos(2 pi j k/n) + sin(2 pi j k/n))` and with the 3 norm scales (1, 1/n, 1/sqrt n). | spec/hartley.yaml `formula` | route O, new n in {1,2,3,5,8,12} |
| D2.24 | walsh_hadamard agrees with `(-1)^popcount(j&k)` in natural order, and in sequency order the rows are sorted by sign changes. | spec/walsh_hadamard.yaml `formula` | route O for n in {1,2,4,8,16,32}; count sign changes per row |
| D2.25 | mdct and imdct agree with the formulas of the spec; for a Princen-Bradley window the overlapped blocks add up to the signal. | spec/mdct.yaml `formula` | route O for N in {2,4,8}; sine window; overlap-add test over 4 blocks |
| D2.26 | polar gives the amplitude, the phase and their standard uncertainties by the first derivative. | spec/polar.yaml `formula` | route O at 10 new points: closed form `var_A = (re^2 var_re + 2 re im cov + im^2 var_im)/A^2`, and the phase analogue |
| D2.27 | The f64 outputs of every function in D2.1-D2.26 are within the tolerance of the spec `validation` entry; the f32 outputs are within the f32 tolerance of the spec. | spec/*.yaml `validation` | compare against each spec tolerance; report the largest ratio |

### D3 Edges

| id | Statement | Input | Check |
|---|---|---|---|
| D3.1 | For each function with `N at least 1` (dft_direct, fft, rfft, irfft, hartley, real_transform and the other transforms), an empty input returns an `InvalidInput` or `Length` error and leaves `out` unchanged. | spec `range_note`; PLAN.md "Design" | call with `&[]`; compare `out` before and after |
| D3.2 | N = 1 works for fft, rfft, irfft, hartley, walsh_hadamard, DCT II-IV, DST I-IV; DCT-I with n = 1 gives an error. | spec/real_transform.yaml `range_note` | call each; check value or error |
| D3.3 | Each of the explicit functions returns an input error that names `x` for NaN, +infinity and -infinity in any single sample, and does not change `out`. | spec `range_note` "values finite" | for each of the functions, 3 non-finite values, first, middle and last position |
| D3.4 | A non-finite `std_dev` item, or a negative one, gives an input error that names `std_dev`, in each `_u` function. | PLAN.md "Uncertainty" | 11 `_u` functions x {NaN, inf, -1, -0.0}; note -0.0 is not negative, so it must be accepted |
| D3.5 | A `std_dev` with a length other than 1 or the number of samples gives a `Length` error (a complex sample: its rule in the spec). | spec/dft_direct.yaml `range_note` | length 0, 2, N+1 |
| D3.6 | `out`, `scratch` and `variance` slices of a wrong length give `Error::Length` with `expected` and `found`, for each function. | spec `range_note`; src/error.rs | call each function with out length one short and one long |
| D3.7 | A scratch slice shorter than `*_scratch_len` gives `Error::Length`; a longer one is accepted. | spec/fft.yaml `range_note` | each of the 6 scratch_len functions |
| D3.8 | Subnormal inputs (f64 5e-324, f32 1e-45) give finite results, no panic, and agree with the oracle within tolerance. | spec/fft.yaml | fft, rfft, real_transform at n=8; route O |
| D3.9 | The largest finite value (f64::MAX, f32::MAX) as input: a result that grows beyond the float range gives an error naming `x` or `Overflow`, not infinity. | spec/fft.yaml `range_note` | fft of [MAX, MAX] gives an error; fft of [MAX, -MAX] is finite and correct |
| D3.10 | f32 overflow where f64 is fine: input 1e30 at n = 1000 passes in f64 and gives an error in f32 (or passes with a correct finite result); never a silent infinity. | PLAN.md "Design"; D45 f32 rule | run both types; no output item is infinite |
| D3.11 | Zero: x all zeros gives all zero output and variance for each function; a negative zero input gives a result equal to zero. | field | property |
| D3.12 | Negative values and large and small magnitudes (1e-300, 1e300) scale linearly: `T(a x) = a T(x)` within tolerance when no overflow occurs. | field | property with a in {2, 1e-10, -3} |
| D3.13 | next_fast_len(0) returns an input error that names `n`; next_fast_len(usize::MAX) returns an error (no wrap, no panic); next_fast_len(1) = 1; a value that is already 2^a 3^b 5^c is returned unchanged. | spec/next_fast_len.yaml `range_note` | direct calls |
| D3.14 | Overflow of an integer product (shape product, scratch length) gives `Error::Overflow`, not a wrap or panic. | PLAN.md "Design" | fftn with shape [2^32-1, 2^32-1] on a 64-bit target; `fftn_scratch_len` result |
| D3.15 | Shape rules: a length of 0 or above 2^32-1, an axis out of range, a repeated axis, and a shape that does not match `x.len()` each give an error; `axes` in any order is accepted. | spec/fftn.yaml `range_note` | 5 calls |
| D3.16 | fftfreq: out empty gives an error; spacing 0, NaN, infinity give an error naming `spacing`; negative spacing is accepted and flips the sign. n=1 gives [0]. | spec/fftfreq.yaml `range_note` | direct calls |
| D3.17 | rfftfreq: n from 1; out of n/2+1 items; same spacing rules as D3.16. | spec/rfftfreq.yaml `range_note` | direct calls |
| D3.18 | walsh_hadamard with a length that is not a power of two (3, 6, 12) gives an error; n = 1 is accepted. | spec/walsh_hadamard.yaml `range_note` | direct calls |
| D3.19 | mdct with an odd length, a zero length, or a window of another length gives an error; imdct output has 2N items. | spec/mdct.yaml `range_note` | direct calls |
| D3.20 | fft_batch: offsets that do not start at 0, fall, or do not end at `x.len()` give an error; an empty `offsets` or one with a single 0 is handled without panic. | spec/fft_batch.yaml `range_note` | 4 calls |
| D3.21 | polar: a value zero within its uncertainty gives an error; a negative or non-finite variance gives an error; a value on the boundary (squared amplitude equal to the largest variance) is decided as the spec says. | spec/polar.yaml `range_note` | 5 points; the boundary case reads the doc comment rule |
| D3.22 | Each regime change in the Fourier code gives one result: the switch between the direct method, the mixed-radix method and Bluestein at the lengths named by PLAN.md or the spec (a prime factor above 5). Lengths 2^k, 3^k, 5^k, 7, 11, 13, 49, a prime near 1009 and a length with a large prime factor all agree with the oracle. | spec/fft.yaml `formula` "Bluestein" | route O; compare each length to the same oracle and to the direct sum |
| D3.23 | The index product `j*k` is reduced modulo N before the angle: at N = 1009 and N = 100003 (if the run time allows) the result has the same accuracy as at N = 8. | spec/fft.yaml `formula` | route O; error ratio is below 10 |
| D3.24 | Each variant of `Error` (`InvalidInput`, `Length`, `Overflow`, `Write`) can be reached from a public call: InvalidInput by NaN, Length by a short `out`, Overflow by D3.9 or D3.14, Write by the case the doc comment of the variant names. A variant that no public call can give is a finding. | src/error.rs lines 8-31 | one call per variant; for Write read its doc comment first |
| D3.25 | The Display text of each error names the argument and the rule (`name`, `reason`, `expected`, `found`, `function`). | PLAN.md "Design" first line | format 4 errors and read |
| D3.26 | A function that returns an error leaves `out` unchanged where that costs nothing, and its doc comment says so. | PLAN.md "Design" | for 10 functions: fill `out` with a sentinel, trigger an error, compare |
| D3.27 | No public function panics for any input (the count of `panic!`, `unwrap`, `expect`, `[i]` indexing that can fail is zero or justified). | PLAN.md "Design"; AGENTS.md 4.3 | `grep -n 'panic!\|unwrap()\|expect(' src/` and a property run on random bad inputs |

### D4 Properties

| id | Statement | Input | Check |
|---|---|---|---|
| D4.1 | Round trip: `fft` then the inverse `fft` with the same Norm::Backward/Forward pair returns x within the tolerance, for 12 lengths. With Norm::Ortho both directions use the same scale. | PLAN.md line 7 | property test; the scale pair as numpy |
| D4.2 | Round trip: `irfft(rfft(x), n)` returns x for even and odd N. | spec/rfft.yaml | property |
| D4.3 | Round trip for rfftn/irfftn and for transform_axes forward then inverse (Fourier axes), within tolerance. | spec/rfftn.yaml, spec/transform_axes.yaml | property on 3 shapes |
| D4.4 | Round trip for hartley (hartley then inverse_hartley), walsh_hadamard (then inverse), mdct/imdct with overlap-add. | spec/hartley.yaml, spec/walsh_hadamard.yaml, spec/mdct.yaml | property |
| D4.5 | Parseval (conservation): with Norm::Ortho, `sum |X|^2 = sum |x|^2` for fft, hartley, walsh_hadamard, and for the orthogonal real kinds (DCT-II/III, DST-II/III, DCT-IV, DST-IV) as scipy ortho. | field | property at 10 random vectors per function; relative gap below the tolerance |
| D4.6 | Linearity: `T(a x + b y) = a T(x) + b T(y)` for every linear function, within tolerance. | field; PLAN.md "Uncertainty" ("y = A x") | property on 12 functions |
| D4.7 | Symmetry: the fft of a real input has `X[N-k] = conj(X[k])`; rfft equals the first N/2+1 bins of fft of the same data as complex numbers. | spec/rfft.yaml; spec/rfftn.yaml `formula` | property; compare `to_bits` or within 1 ulp as the spec says |
| D4.8 | Shift theorem: a circular shift of x by s multiplies X[k] by `e^(-+2 pi i s k/N)`. | field | property at 4 lengths |
| D4.9 | Convolution theorem: `ifft(fft(a) * fft(b))` equals the circular convolution of a and b. | field | property at N in {7, 12, 17} |
| D4.10 | Impulse and constant: the fft of a unit impulse is flat; the fft of a constant is N at bin 0 and zero elsewhere (Norm::Backward). | field | direct values |
| D4.11 | The fft of x and the dft_direct of x agree within the tolerance for N up to 64 (two independent methods). | spec/dft_direct.yaml | property over 20 lengths |
| D4.12 | DCT/DST identities: DCT-II and DCT-III are inverse up to scale; DCT-I, DCT-IV and DST-I, DST-IV are their own inverse up to scale; the DST-II of x equals the DCT-II of the sign-alternated x, reversed (as the field states). | spec/real_transform.yaml `formula` | property; check the last identity against scipy where available |
| D4.13 | Walsh-Hadamard: applied two times it gives `n * x` (natural order, Norm::Backward); the matrix is symmetric. | spec/walsh_hadamard.yaml | property |
| D4.14 | Hartley: `H(x) = Re(F x) - Im(F x)` for real x (F with the `-` sign of the exponent). | spec/hartley.yaml | property against fft |
| D4.15 | MDCT time-domain aliasing: with a Princen-Bradley window the sum of two overlapped imdct halves equals the signal (the aliasing terms cancel). | spec/mdct.yaml | property over 4 blocks |
| D4.16 | next_fast_len is monotone (n <= m gives next_fast_len(n) <= next_fast_len(m)), idempotent, and `next_fast_len(n) >= n`. | spec/next_fast_len.yaml | property for n in 1..2000 |
| D4.17 | fftfreq is the set `{k/(n*spacing)}` with no repeat; its entries are the bin centres of fft; the sum of fftfreq(n) is `-0.5/spacing` for even n and 0 for odd n (as the formula gives). | spec/fftfreq.yaml `formula` | direct sums |
| D4.18 | fftshift then ifftshift (and the reverse) is the identity for even and odd lengths and any axes; fftshift of fftfreq is rising. | spec/fftshift.yaml `formula` | property |
| D4.19 | Variance: it is not negative, symmetric for the covariance part (var(Re)*var(Im) >= cov^2 for each output), and scales with `std_dev^2`. | PLAN.md "Uncertainty" | property on 5 `_u` functions |
| D4.20 | Uncertainty against Monte Carlo: for a linear function the variance agrees with a fixed-seed run of 20000 draws within the sampling error; for polar (not linear) the same run agrees within the first-order bound named in the doc. | PLAN.md "Uncertainty" | script with a fixed seed; at most 20 s |
| D4.21 | Determinism: two calls with the same input give the same bits; the bits do not depend on the scratch content (a scratch filled with 0 or with a sentinel gives the same output). | PLAN.md "Design" ("same bits everywhere") | property on 10 functions |
| D4.22 | Bit-identity across platforms: the fixture replay results equal on the targets the gate has (x86_64 and wasm; others if present) because all elementary functions come from `libm`. | PLAN.md line 7 | compare a hash of the outputs of a fixed input set from the native and wasm builds |
| D4.23 | Limit: for `std_dev` very small (1e-300) the variance is zero or subnormal and not NaN. | PLAN.md "Uncertainty" | direct call |

### D5 Bindings agree

Present on the base: C (capi/, header `capi/include/ricemath_spectral_core.h`, 74 `rm_spectralcore_*` functions: f64 and `_f32` forms), wasm (wasm/src/lib.rs exports `rmw_alloc`, `rmw_free`, `rmw_polar` and re-exports the C names; wasm/js/index.d.ts has 32 exported functions), Go pure (go/, generic functions), Go cgo (go/cgo/spectralcorecgo.go, 50 exported functions), Python ctypes (python/pyrmathspectralcore/, 24 public functions). A function an open binding row will add is not a finding.

| id | Statement | Input | Check |
|---|---|---|---|
| D5.1 | C: each Rust public function (D1.1, D1.6) has an `rm_spectralcore_<name>` and an `_f32` form in the header, including the 6 `*_scratch_len` functions and `next_fast_len`. | capi header | `grep -o 'rm_spectralcore_[a-z0-9_]*(' capi/include/*.h \| sort -u`; compare with `pub use` names |
| D5.2 | C: the header defines a return code for each Rust `Error` variant (INVALID_INPUT 1, LENGTH 2, OVERFLOW 3; Write is mapped) plus NULL_POINTER 4 and INTERNAL 5; a call with a null pointer returns NULL_POINTER and does not crash. | header lines 13-18 | `grep -n 'RM_SPECTRALCORE_' header`; call with a null pointer from a C scratch program |
| D5.3 | C: the `detail` out parameter gives the argument name and the rule, as the Rust variant does (name, reason, expected, found). | capi/src/lib.rs `Detail` | call a function with NaN and read `detail` |
| D5.4 | C: every export is `catch_unwind`-safe: a panic never leaves an export; each `unsafe` has a `// SAFETY:` comment. | AGENTS.md 4.3; capi/src/lib.rs header comment | `grep -c 'unsafe' capi/src/lib.rs` against `grep -c 'SAFETY' capi/src/lib.rs` |
| D5.5 | C: values and errors agree with Rust: fixture replay (values.tsv) within the route tolerance for each function with a fixture. | tests/fixtures/values.tsv columns | build capi; replay 20 fresh oracle points for 6 functions; bits equal to Rust (the C library calls the Rust code) |
| D5.6 | wasm: the JS surface (wasm/js/index.d.ts) exposes dft_direct-class, fft, rfft, irfft, realTransform, inverseRealTransform, fftn, rfftn, irfftn, transformAxes, fftBatch, fftfreq, rfftfreq, fftshift, ifftshift, nextFastLen, polar, hartley, inverseHartley, mdct, imdct, walshHadamard, inverseWalshHadamard. A public Rust function with no JS name is listed (not a finding when an open row adds it). | wasm/js/index.d.ts; PLAN.md row 5 | `grep -n 'export function' wasm/js/index.d.ts`; compare with D1.1 and D1.6 |
| D5.7 | wasm: an error becomes a JS exception that carries the code and the argument name; each of the four Rust variants maps to one distinct message. | wasm/js/index.js (names only) | call with NaN, short out, overflow shape; check 3 messages differ |
| D5.8 | wasm: the f32 and f64 forms both exist, and the replay of the fixtures gives the C results within the route tolerance. | wasm/js; header | node script on 10 points |
| D5.9 | wasm: `rmw_alloc` and `rmw_free` pair up; a memory release leaves `memoryBytes` unchanged after 1000 calls (no leak). | wasm/src/lib.rs | node loop; compare `memoryBytes()` |
| D5.10 | Go pure: each function of D1.1 and D1.6 exists as an exported generic function over float32 and float64 (Fft, FftU, Rfft, Irfft, Rfftn, Irfftn, Hartley, Mdct, WalshHadamard and so on, 40 names). | `grep -n '^func [A-Z]' go/*.go` | compare names with `pub use` |
| D5.11 | Go pure: the errors `ErrInvalidInput`, `ErrLength`, `ErrOverflow`, `ErrWrite` exist, one for each Rust variant, and `errors.Is` works on the typed errors. | go/errors.go lines 8-26 | `grep -n 'Err' go/errors.go`; a scratch Go test with `errors.Is` |
| D5.12 | Go pure: uses the standard library only (no `require`, no `go.sum`). | AGENTS.md 4.8 | `cat go/go.mod`; `ls go/go.sum` fails |
| D5.13 | Go pure: replay of the fixtures within the route tolerance; fresh points from the oracle agree with Rust within 2 ulp or the stated tolerance (Go has its own math code, so the bits can differ). | go; spec tolerances | `go test` on a scratch file with 20 new points; or compare outputs from a fresh oracle run |
| D5.14 | Go cgo: each exported function of go/cgo/spectralcorecgo.go (50 names; f64 and F32) matches a C function of the header. The missing ones (for example Rfftn, Irfftn, Hartley, Mdct, WalshHadamard, if absent) are listed and compared with the open task rows. | go/cgo/; capi header | compare `grep -n '^func [A-Z]'` with D5.1; list gaps |
| D5.15 | Go cgo: the C return codes 1-5 map to the sentinel errors of go/errors.go (INVALID_INPUT, LENGTH, OVERFLOW, and the other codes to a defined error). | go/cgo; capi header | a call with each failing case; `errors.Is` |
| D5.16 | Go cgo: values equal the C values bit for bit. | capi header | same input in Go cgo and C; compare bits |
| D5.17 | Python ctypes: each public Python function (dft_direct, fft, rfft, irfft, real_transform, inverse_real_transform, fftn, rfftn, irfftn, transform_axes, fft_batch, fftfreq, rfftfreq, fftshift, ifftshift, next_fast_len, iter_fast_len, polar, hartley, inverse_hartley, mdct, imdct, walsh_hadamard, inverse_walsh_hadamard) has the same name as the Rust function, and the `std_dev` argument is optional and gives the uncertainty (PLAN.md "Uncertainty": `f` with `std_dev`, not `f_u`). | python/pyrmathspectralcore/__init__.py `def` lines; PLAN.md "Uncertainty" | `grep -n '^def ' python/pyrmathspectralcore/__init__.py` |
| D5.18 | Python ctypes: each error code maps to a Python exception class or `ValueError`-type error with the argument name; four variants distinct. | python/pyrmathspectralcore/_native.py | call with NaN, short window, overflow shape |
| D5.19 | Python ctypes: f32 and f64 are both reachable (the doc says how) or the missing f32 is stated; the replay of the fixtures agrees with Rust within the route tolerance and with numpy for 10 fresh points. | python/pyrmathspectralcore | Python script; route X |
| D5.20 | Cross-binding: for 10 fresh oracle points per function family, C, wasm, Go cgo and Python give the same value within the route tolerance (bits equal for those that call the Rust library). | all bindings | compare 5 outputs |
| D5.21 | Cross-binding: the same bad input gives the same error class in every binding present (NaN, short out, overflow, zero length). | all bindings | table of 4 cases x 5 bindings |
| D5.22 | The C library, wasm, Go, Python ctypes and pyo3 are in the done bar by owner decision (plans 13 and 41). A PLAN.md sentence that calls them later (Rows item 5) is a doc finding only. If pyo3 is absent from the base it is listed as absent and not a finding. | task text; PLAN.md "Rows" 5 | `ls python/`; report |

### D6 Docs

| id | Statement | Input | Check |
|---|---|---|---|
| D6.1 | Each public Rust item (functions, types, constants, enum variants) has a doc comment; `#![deny(missing_docs)]` or the lint equals. | AGENTS.md 4.2 | `grep -n 'missing_docs' src/lib.rs Cargo.toml`; `cargo doc` with `-D missing_docs` |
| D6.2 | Each public function doc states: units (or "unitless"), valid range, citation (or the source in docs/bibliography/functions.toml), and the f32 rule. | AGENTS.md 3a, 4.2; owner decision D45 | read the doc of 25 functions; mark each item |
| D6.3 | The f32 rule is stated for each function: formulas with published f64 coefficients compute in f64 and round once; general algorithms and types use the caller's number type; the doc says which. | owner decision D45 | the doc of each function names one of the two |
| D6.4 | Each public function has one example that compiles and runs as a doc test. | AGENTS.md 4.2 | `cargo test --doc` lists the example of each function; count equals the count of public functions |
| D6.5 | Each doc comment names its errors and says whether `out` is unchanged on error. | AGENTS.md 4.2; PLAN.md "Design" | read 10 docs |
| D6.6 | Every function in `docs/bibliography/functions.toml` has a source and a method section in docs/methods/; `python3 -I tools/bibliography.py --check` passes; a formula is "published in ...", never "public domain". | AGENTS.md 3a | run the check; `grep -rn 'public domain' docs/ src/` |
| D6.7 | `docs/missing-citations.txt` and `docs/bibliography/first-gaps.txt` list only functions whose source is a paid standard, each with the stated reason; no other gap. | AGENTS.md 3a.3 | read both files |
| D6.8 | Documents use short simple sentences; no document names a build machine, a development branch, an absolute path of a machine or a person other than the copyright holder and the cited authors. | AGENTS.md 1.4, 4.6 | `grep -rn '/home/\|/data' docs/ src/ README.md`; read |
| D6.9 | The README function list and CHANGELOG match the public surface (every name of D1.1 and D1.6 is in README). | AGENTS.md 3.1 | compare the lists |
| D6.10 | The uncertainty doc says that the errors of two samples are independent, and for a non-linear function says that the first derivative is used. | PLAN.md "Uncertainty" | read the docs of `_u` functions and polar |
| D6.11 | PLAN.md "Status" and "Rows" agree with the base (the crate is published as 0.1.0; rows 5 binding sentence). A stale sentence is a doc finding. | PLAN.md lines 3, 50-55 | read |
| D6.12 | Each binding has a README or doc that lists its functions and the error mapping (go/README.md, wasm/js/README.md, python/README.md, docs/c-api.md, docs/go.md). | docs/ list | `ls`; read the function list |

### D7 Tests mean what they say

| id | Statement | Input | Check |
|---|---|---|---|
| D7.1 | Each value of tests/fixtures/values.tsv comes from tools/oracle/gen_fixtures.py (mpmath, 40 digits) and never from the crate: the generator does not import or call the crate; `tests/fixtures/MANIFEST` matches the file. | AGENTS.md 2.1; PLAN.md "Fixtures" | `grep -n 'import\|subprocess\|cargo' tools/oracle/gen_fixtures.py`; MANIFEST check of the gate; regenerate in a scratch folder and `cmp` (if mpmath is installed) |
| D7.2 | Each function of D1.1 and D1.6 has at least one fixture row in the f64 form and one in the f32 form, and one error row where the spec has an input rule. | PLAN.md "Fixtures"; spec `fixture` field | `cut -f1 tests/fixtures/values.tsv \| sort \| uniq -c` against the list |
| D7.3 | The fixtures use the unnormalised `scipy.fft` form for the real transforms, as PLAN.md says. | PLAN.md "Fixtures" | compare 3 rows with scipy where available |
| D7.4 | No test tolerance is wider than the spec allows: for each test that names a spec file, its tolerance is less than or equal to the spec tolerance. | spec `validation`; tests | read tolerance constants (`grep -n 'tol\|EPS\|ulp' tests/*.rs`) and compare |
| D7.5 | No test is `#[ignore]` without a reason string; no test is commented out. | AGENTS.md 2.3 | `grep -rn '#\[ignore' tests/ src/ capi/ wasm/ go/ python/`; each has `= "reason"` |
| D7.6 | Each `validation` entry of each spec names a test that exists (file and test name). | spec/*.yaml `validation` | script: for each `test:` string, `grep -n "fn NAME" FILE` |
| D7.7 | Each test checks a value, not only that the call returns Ok (a test with no assertion on the output is listed). | field | count tests with `assert` on output vs. on `is_ok()` only |
| D7.8 | Test files put `#[cfg(test)]` before `mod common;` and each helper, as AGENTS.md 2.3 states. | AGENTS.md 2.3 | `grep -n 'mod common' -B1 tests/*.rs` |
| D7.9 | Each new test of the repository runs under 1 minute and the whole gate runs without network. | standing rule 4; AGENTS.md 4.4 | `time cargo test`; the gate has no download step |
| D7.10 | `docs/validation-report.json` is made again by the gate and equals the committed file; it lists each function with its routes (O, X, P). | tools/gate.sh line 151 | `cmp` as in the gate |
| D7.11 | Mutation: a deliberate fault (a sign of the exponent, a scale of 1/n) in one place is caught by at least one test, for 5 faults at fft, rfft, real_transform, fftshift, polar. SKIPPED unless a tool run is authorised; otherwise a read of the assertions. | field | cargo-mutants request or a read |
| D7.12 | Binding tests replay the same fixtures (values.tsv) and use the same tolerances as the Rust tests; none has a wider one. | go/*_test.go, python/*/tests/, capi/tests/ names | compare the tolerance constants of each binding with D7.4 |
