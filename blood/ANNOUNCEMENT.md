Status: draft for the owner. Not posted.

Before a post, the owner checks:
- The repository is public.
- The tag or commit of the install line exists.
- The rules of the venue were read again on the day of the post.
- The Blood version of the text is still the tested one.

## Venues

### Blood first-party package list (`blood guide packages`)

- **Name:** Blood first-party package list
- **Link:** `blood guide packages` (compiler built-in guide, Blood 0.0.25)
- **What it is:** The compiler's own list of first-party packages (`source: .Blood` fetches at the compiler's `vX.Y.Z` tag).
- **Who may post:** Not applicable (compiler built-in); Blood has no package registry (`blood/README.md`).
- **Posting rules:** `not read in this run` (no web pages read; `blood guide packages` only documents `Package`, `Workspace`, and `blood pkg` commands).
- **Account necessary:** `not read in this run`
- **Form:** `not read in this run`
- **Date read:** 2027-01-02 (compiler output only)

### Blood GitHub repository (`https://github.com/anomalyco/blood`)

- **Name:** Blood GitHub repository (README, contribution rules, discussions, package list, chat or forum links)
- **Link:** https://github.com/anomalyco/blood
- **What it is:** `not read in this run`
- **Who may post:** `not read in this run`
- **Posting rules:** `not read in this run` (rules page: `not read in this run`)
- **Account necessary:** `not read in this run`
- **Form:** `not read in this run`
- **Date read:** `not read in this run`

## Announcement Texts

### Short text (at most 280 characters)

`ricemath_spectral_core` for Blood 0.0.25: 73 Fourier, real, Hartley, Walsh-Hadamard, MDCT, and frequency functions with exact uncertainties (`_u`) and `f32` (`_f32`) forms. Native Blood, `caps: []`, no C code, 0 heap allocations. MIT OR Apache-2.0.

### One-paragraph text

`ricemath_spectral_core` is a native Blood package (`caps: []`, no C or Rust code) for Fourier transforms with exact output uncertainties, following NumPy conventions. It provides 73 functions (40 `f64`/generic/length functions and 33 `_f32` forms) across discrete Fourier, real, Hartley, Walsh-Hadamard, MDCT, multi-axis, and mixed-axis transforms, plus frequency helpers. Each function writes into a caller slice with zero heap allocations and matches the Rust library bit-for-bit across 162,497 replay lines and 119 Blood unit tests on Blood 0.0.25. Blood is pre-alpha and this package is young. Not in this language: `polar`/`polar_f32`, 1D `real_transform` forms (use `transform_axes`), and `_ratio`/`_i64`/`_u`/`_propagate` number forms. Licensed under MIT OR Apache-2.0. Add it with `blood pkg add github:ricemath/ricemath-spectral-core@TAG-OR-COMMIT --path blood/spectral_core` and report faults at https://github.com/ricemath/ricemath-spectral-core.

### Long text

**Title:** `ricemath_spectral_core`: Fourier Transforms with Exact Uncertainties for Blood 0.0.25

`ricemath_spectral_core` brings Fourier transforms with exact output uncertainties to Blood, following NumPy conventions. It is a native Blood package with `caps: []` and no C or Rust dependencies.

The package provides 73 computing functions: 40 `f64`, generic, and length functions, plus 33 `_f32` forms. These cover arbitrary-length DFT, FFT, real FFT, Hartley, Walsh-Hadamard, MDCT, multi-axis, and mixed-axis transforms, along with `fftfreq`, `rfftfreq`, `fftshift`, and `ifftshift`. Every transform has a `_u` form that propagates input standard deviations into exact output variances and covariances. Functions hold no hidden state, write into caller-provided slices, and perform zero heap allocations across all 40 benchmarks.

In the repository tests on Blood 0.0.25, all 119 Blood unit tests pass, and all 162,497 replay lines match the Rust library bit-for-bit. On Linux x86_64 with Blood 0.0.25 (under high background load), removing internal allocations and precomputing trig tables made `bench_hartley_u` ~12x faster (3690-3890 ns to 256-316 ns) and `bench_dft_direct_u` ~6x faster (3586-4491 ns to 648-694 ns).

Blood itself is pre-alpha and changes often, and this package is young. Some items are not in this language: `polar` and `polar_f32`, the 1D `real_transform` functions (use `transform_axes` instead), and the `_ratio`, `_i64`, `_u`, and `_propagate` number forms.

The package is licensed under MIT OR Apache-2.0. Add it to your project with:

```sh
blood pkg add github:ricemath/ricemath-spectral-core@TAG-OR-COMMIT --path blood/spectral_core
```

Report faults at https://github.com/ricemath/ricemath-spectral-core.

## Proof of Statements and Numbers

- Native Blood package, no C or Rust library, `caps: []`, MIT OR Apache-2.0, pre-alpha Blood 0.0.25, install command, fault/repo URL, and `Not in this language:` list: `blood/README.md`, `blood/spectral_core/package.blood`
- 73 computing functions (40 `f64`/generic/length + 33 `_f32`), 0 heap allocations across 40 benchmarks, 119 Blood unit tests, 162,497 bit-for-bit Rust replay lines, and benchmark timings (`bench_hartley_u`, `bench_dft_direct_u`) with conditions (Linux 7.0.0-44-generic x86_64, Blood 0.0.25, high background load): `blood/PERFORMANCE.md`
- Blood version `0.0.25` and `blood guide packages`: `blood --version` and `blood guide packages`
- No Blood release tag exists yet: `git tag -l`
