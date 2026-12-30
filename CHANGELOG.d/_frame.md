# Changelog

## Unreleased

- A review (with `SKYBUILD_REVIEW_BASE` set to the base commit) runs only the gate steps of the languages that changed, and the whole gate when a shorter step fails; the merge gate runs every step as before.
<!-- parts -->
- Documentation only: `README.md` and the crate text of `src/lib.rs` show the dependency line with `default-features = false` for a system without the standard library, and say what the feature `std` gives (no code today). The library has no other feature to select.
- Pages for Kotlin, PHP, Swift and Visual Basic (packages in preparation), the plain names in the Languages line, and a gate step for each folder.
- The C shared library now names its file, not the build folder, so a program that links with it starts on another Mac or Linux machine.
- Node examples on the npm page now load the wasm file from the installed package.
- Documentation only (SVERIF F4): the doc comments of `hartley`, `inverse_hartley`, `hartley_u`, `mdct`, `imdct`, `walsh_hadamard` and `inverse_walsh_hadamard` give units, the float rule, the error guarantee for `out`, and a tested example. `README.md` lists them. `PLAN.md` has the current status and the scope inventory against numpy and scipy.
- `NOTICE` has the licence texts of the crates that the compiled packages contain. `tools/third_party_notices.py` writes that last section (`--write`) and the gate checks it (`--check`). libm is MIT only, and the first part of `NOTICE` says so. The wheel, the npm package and the C archive carry `NOTICE` with the licence files.
- `fft`, `dft_direct`, `rfft` and `irfft` (and so the `_u` forms) return `Error::InvalidInput` naming `x` when the result is beyond the float range, not Ok with NaN or infinity. `out` is not trusted after that error (SVERIF F3).
- The Alpine job keeps the star of the `.crate` glob expanded (`set +f`) and prints the count when it finds no single file. The emulated job registers the QEMU emulators with `tonistiigi/binfmt` before the cross tests, and the s390x and powerpc64le jobs fail when the binfmt version is missing or older than 8. `tests/platform_alpine_and_emulator.rs` checks both and is left out of the package.
- The gate and the platform workflow test the unpacked crate package, with no python3, node or git. Tests that read the repository or start a program (`bibliography`, `c_release_workflow`, `first_release_files`, `language_coverage`, `maven_workflow`, `nuget_workflow`, `validation_report_coverage`, `workflow_uses`, `package_tested_as_shipped`) are left out of the package and still run in the gate through `cargo test`.
- The Python type check passes, and the gate fails when mypy is missing.
- `tools/check_language_functions.py` compares each language folder with the functions of the C header, with a self-test; `docs/language-coverage.md` lists the exceptions. The gate runs both.
- The Ada crate has `Rfftn`, `Irfftn`, `Rfftn_Scratch_Len` and `Irfftn_Scratch_Len` (in `Generic_Axes`), with tests of the cases of `tests/realn.rs` and a page in `docs/ada.md`. The Ada crate also has `Rfftn_U` and `Irfftn_U` (f32 and f64). `tools/check_ada_coverage.py` in the gate fails when a public Rust function has no Ada section and no reason.
- Each public function has a spec file in `spec/`. `tools/check_specs.py` checks them. The example `validation_report` replays the fixtures and writes `docs/validation-report.json`; the gate makes it again and compares.
- The Ada crate has `Generic_Trig` with `Hartley`, `Inverse_Hartley`, `Hartley_U`, `Mdct`, `Imdct`, `Walsh_Hadamard` and `Inverse_Walsh_Hadamard`, tests for f32 and f64, and a page in `docs/ada.md`.
- The C# binding has `Hartley`, `InverseHartley`, `HartleyU`, `WalshHadamard`, `InverseWalshHadamard`, `Mdct`, `Imdct`, `Rfftn`, `RfftnU`, `Irfftn` and `IrfftnU`, with 32-bit forms where the C library has them (not the `_u` 32-bit forms), tests and README rows.
- The test and wheel workflows call `platform-tests.yml` and `platform-wheels.yml` of this repository. A test checks each `uses:` line.

## 0.1.0 - 2026-12-24

- The new transforms (`rfftn`, `irfftn`, types V to VIII, Hartley, MDCT, Walsh-Hadamard, with `_u` forms) are in the Fortran, COBOL and Java bindings, with pages and tests. Ada has none of them yet.
- The new transforms (`rfftn`, `irfftn`, types V to VIII, Hartley, MDCT, Walsh-Hadamard, with `_u` forms) are in the Perl, MATLAB, Excel, excel-xll and R bindings, with fixture replays and pages.
- The new transforms (`Rfftn`, `Irfftn`, types V to VIII, Hartley, MDCT, Walsh-Hadamard, with `_u` forms where Rust has them) are in the Go module, with fixture tests and examples in `docs/go.md`.
- The new transforms (`rfftn`, `irfftn`, types V to VIII, Hartley, MDCT, Walsh-Hadamard) are in the C library, the wasm package and the Python package.
- NuGet package `RiceMath.SpectralCore` with the C library for five platforms, and the workflow `nuget.yml`. See `csharp/README.md`.

- More transforms: cosine and sine types V to VIII (new values of `RealKind`, used through `real_transform`), the Hartley transform, the MDCT with its inverse, and the Walsh-Hadamard transform in natural and sequency order, with `_u` forms. See `docs/pages/functions.md`.

- Real transforms along chosen axes of an N-d array: `rfftn`, `irfftn`, their `_u` forms, `rfftn_scratch_len` and `irfftn_scratch_len`. They give the half spectrum of real data.

- COBOL copybooks and direct C calls in `cobol/`, with both float widths, uncertainty calls, fixture tests, a user page, and a required GnuCOBOL gate step.
- The Fourier transforms keep one table of roots, so they run about 2.6 times faster at 1,024 and 65,536 points. The results are the same bits. The scratch length from `fft_scratch_len` and `real_scratch_len` is longer: 16 and not 8 for 8 samples. See `docs/benchmarks.md`.

- Java package `com.ricemath.spectralcore` in `java/` over the C library, with replay tests and a user page.
- Java jar with the C library for each platform (`java/pom.xml`, `.github/workflows/maven.yml`): one dependency, no C library to install. A `v*` tag publishes to Maven Central.

- Prebuilt C library archives for Linux, macOS and Windows (x86_64 and aarch64) from `.github/workflows/c-release.yml`. A `v*` or `c-v*` tag publishes them with `SHA256SUMS.txt`. See `docs/c-api.md`.

- The Python package in `python/`: `pyrmathspectralcore` over the C library with ctypes, no dependency, type hints, `SpectralError` (a `ValueError`), `std_dev` on each function, tests in `python/` that replay the fixtures from 4 threads, `python/README.md` and a gate step. Not published.

- The wasm package in `wasm/`: a crate for `wasm32-unknown-unknown` with plain exports (no wasm-bindgen), the ES module `wasm/js/index.js` with its `.d.ts`, `package.json`, a Node replay of the fixtures (`wasm/js/test.mjs`) and `wasm/js/README.md`. Not published.
- The C library in `capi/`: an export `rm_spectralcore_<name>` and `rm_spectralcore_<name>_f32` for each public function, the header `capi/include/ricemath_spectral_core.h` written by `tools/gen_capi.py`, a C test and `docs/c-api.md`.
- Cosine and sine types I to IV, their inverses and exact standard uncertainties.
- Transforms along chosen axes of an N-d array with exact uncertainties: `fftn`, `fftn_u`, `fftn_scratch_len`, `fftfreq`, `rfftfreq` (it takes `n`), `fftshift` and `ifftshift`.
- A different transform on each axis and batches of rows of unequal length, with exact uncertainties: `AxisKind`, `transform_axes`, `transform_axes_u`, `fft_batch`, `fft_batch_u` and their scratch length functions.

- Seed: `dft_direct`, `dft_direct_u`, `polar`, types `Complex`, `ComplexVariance`, `Direction` and `Norm`, the error type, the fixtures and the gate.
- Fourier transforms of any length: `fft`, `rfft`, `irfft`, their `_u` forms, `fft_scratch_len` and `next_fast_len`.
