KEY_TAIL: SVERIF-FIX-R4-1-BINDING-ERROR-BITS
TITLE: Spectralcore SVERIF fix R4 1: bind error and bit comparisons
SIZE: m
DEPENDS_ON: none
TEXT: F4 (grade B), D5.11, D5.15, D5.16, D5.18 and D7.12. No ignored test to turn on. Add the missing comparisons: a cgo call that induces C status 4, a cgo-against-native-C bit comparison on the fresh points, the full Python error matrix of Rust variants and C statuses, and a complete binding-factor against Rust-factor audit. Where a case cannot be reached from a public call, record it as unavailable with the reason. Files it may change: tests/sverif.rs, go/cgo/spectralcorecgo_test.go, go/errors_test.go, python/tests/test_package.py, wasm/js/test.mjs, capi/tests/exports.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the cgo binding and a short caller buffer, when status 4 is induced, then the Go error keeps its class and argument name (go/cgo/spectralcorecgo_test.go).
2. Given the fresh points of tools/sverif/fresh_points.py, when cgo and the native C export run, then every result has equal bits (go/cgo/spectralcorecgo_test.go, capi/tests/exports.rs).
3. Given NaN, zero length, overflow and short buffers, when Python is called, then the table records kind and argument for each Rust variant and C status (python/tests/test_package.py).
4. Given each binding tolerance, when it is compared with the Rust factor of its family, then none is wider and the report states the result for D7.12.

KEY_TAIL: SVERIF-FIX-R4-2-DOCS-AND-CITATIONS
TITLE: Spectralcore SVERIF fix R4 2: audit documents and citations
SIZE: m
DEPENDS_ON: none
TEXT: F4 (grade B), D6.6, D6.7, D6.8 and D6.12. No ignored test to turn on. Fetch a permitted source for fft, real_transform, N-d, mixed and polar entries through the owner's source flow (never invent one), or record the paid-standard reason. Add a document wording audit over all documents and a function-by-function audit of the binding pages. Files it may change: docs/bibliography/, docs/missing-citations.txt, docs/*.md, tests/user_pages.rs, docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/bibliography/functions.toml, when `python3 -I tools/bibliography.py --check` runs, then every function lists a read source with a locator or a closure reason.
2. Given docs/missing-citations.txt, when it is read, then each gap is a paid-standard-only case with its reason.
3. Given all documents, when the wording audit runs, then each reported violation is corrected (tests/user_pages.rs).
4. Given each binding page, when the audit runs, then it lists every function and its error map (tests/user_pages.rs).

KEY_TAIL: SVERIF-FIX-R4-3-PYO3-BINDING-CHECK
TITLE: Spectralcore SVERIF fix R4 3: check the merged PyO3 binding
SIZE: m
DEPENDS_ON: none
TEXT: F4 (grade B), D5.22. No ignored test to turn on. After SPECTRALCORE-SVERIF-FIX-R3-6-PYO3-BINDING merges, check the PyO3 package against the done bar with the oracle fresh points and the error table. Files it may change: tests/sverif.rs, python/tests/test_package.py, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the merged PyO3 package, when the surface test runs, then every public family is present (python/tests/test_package.py).
2. Given the fresh points and invalid inputs, when the PyO3 replay runs, then values meet the Rust tolerances and errors keep the argument name.

KEY_TAIL: SVERIF-FIX-R4-4-SPEC-LIMITS-MUTATION
TITLE: Spectralcore SVERIF fix R4 4: complete spec limits and mutation check
SIZE: m
DEPENDS_ON: none
TEXT: F4 (grade B), D7.4 and D7.11. No ignored test to turn on. Give every spec with property-only validation entries a numeric limit and audit the test constants against it. Run the mutation campaign through a NEEDS_INPUT cargo-mutants request for one module; claim no score that was not run. Files it may change: tests/sverif.rs, spec/ (only the validation limit lines), docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each spec, when the tolerance audit runs, then every validation entry has an explicit limit and no test constant exceeds it (tests/sverif.rs, spec_tolerance_audit).
2. Given a cargo-mutants outcome file for one module, when it is read, then the report states the caught and missed counts and names each missed mutant.

## Open-finding repair record

This record supplements the work packets above. It does not change their plans.
The commands below are focused checks. The merge tests own the full gate.
No grade is assigned here.

| Finding | State | Proof or reason |
|---|---|---|
| F1 | repaired | `mw-test --full tests/sverif.rs`: `cgo_exports_the_whole_c_header` passes without ignore. |
| F2 | repaired | The earlier C example and smoke repair remains in `capi/tests/`. This run adds no C API function. |
| F3 | repaired | `mw-test --full tests/sverif.rs`: `a_result_beyond_the_float_range_is_an_error` passes without ignore. |
| F4 | open | The rows below state each remaining proof limit. Passing the focused tests does not close the parent finding. |
| F5 | repaired | `mw-test --full tests/sverif.rs`: `error_write_can_be_reached_from_a_public_call` checks the three-variant Rust enum and a public Length error. No writer call is claimed. |
| F6 | repaired | The prior workspace-boundary repair remains in the package replay. Its recorded proof is `tests/package_tested_as_shipped.rs::local_temporary_directory_is_isolated`. The full gate is reserved for merge tests. |
| D4.20 | repaired | The existing `polar_sampling_remainder` test passes in `mw-test --full tests/sverif.rs`. |
| D4.21 | repaired | The existing `scratch_contents_do_not_change_fourier_or_real_transform_bits` test passes in `mw-test --full tests/sverif.rs`. |
| D4.22 | repaired | The existing `native_wasm_bits` test passes in `mw-test --full tests/sverif.rs`. This run does not claim a new wasm execution. |
| D5.4 | repaired | `mw-test --full -p ricemath-spectral-core-capi --lib an_induced_panic_becomes_internal_status_and_detail` passes. A controlled panic exercises the same private finish handler used by the audited exports. It checks status 5, cleared argument, internal-error text and a null detail pointer. No production panic hook is added. |
| D5.5 | repaired | `mw-test --full -p ricemath-spectral-core-capi capi/tests/exports.rs` passes 22 tests. Fresh rFFT and polar replays now join the DFT and real-transform replays. They compare the independent oracle and exact native Rust bits. Existing export tests cover the remaining real-axis and trig families. |
| D5.7 | partly repaired | `mw-test --full wasm/tests/raw_fresh.mjs` passes 12 tests. It checks raw FFT, rFFT and real-transform error details for both widths: NaN, short output, null input and empty input. The remaining raw ABI families still need their error replay. This is not a complete all-family check. |
| D5.8 | partly repaired | `mw-test --full wasm/tests/raw_fresh.mjs` replays every fresh FFT, rFFT and real-transform row for f32 and f64 at factors 16, 16 and 48 times type epsilon and row scale. A raw all-family replay, including N-d and mixed transforms, remains to be written. |
| D5.11 | open | A public Go Write producer cannot be supplied by the Rust core: the core has no writer argument and its enum has three variants. `go/errors_test.go::TestTypedErrorsForFloat32AndFloat64` covers the reachable errors and the legacy Go Write type separately. The four-producer claim is unavailable. |
| D5.15 | open | A short Go slice gives C status 2, not status 4. `ptr` returns nil only for an empty slice, whose C length is also zero. Safe public wrappers cannot express a null pointer with positive length. `go/cgo/spectralcorecgo_test.go::TestCgoErrorTableForNaNZeroLengthOverflowAndShortOutput` passes for statuses 1 to 3. Status 4 remains a formatted error if the boundary ever supplies it. No synthetic status is called an induced C error. |
| D5.16 | repaired | `go test ./cgo -count=1` from `go/` passes. `TestFreshDftBitsMatchNativeC` builds `go/cgo/testdata/native_bits.c` and runs it in a separate process. Every fresh DFT component has the same bits through C and cgo, for f32 and f64, both directions and all norms. |
| D5.18 | repaired | `PYTHONPATH=python python3 -m unittest python.tests.test_package` passes. `ErrorTable.test_cross_binding_errors` checks the public overflow class, kind and name. `ErrorTable.test_c_status_matrix` induces C statuses 1, 2, 3 and 4, then checks their Python mapping. Status 5 is an internal unwind boundary, not a fourth Rust variant. No public Python call has a caller-owned output buffer or a null pointer argument. |
| D5.22 | open | Cannot close with the merged PyO3 surface alone. It registers fft, rfft, irfft, next_fast_len and fftfreq. `python/pyo3/tests/replay.rs::fresh_points_and_error_matrix` adds fresh FFT and rFFT replay at 16 epsilon times scale, plus all three reachable core error classes and names. The other transform families are not registered. Full surface support still needs implementation. |
| D6.6 | open | For Cooley and Tukey 1965, Bluestein 1970 and Makhoul 1980: nobody read the paper here. No paper is fetched and the register keeps read = "none". `docs/methods/derivations.md` derives radix decomposition, chirp convolution, real kernels, tensor maps and polar propagation. It names direct-sum tests. This closes the derivation gap, not the unread-source finding. |
| D6.7 | open | The named-paper gaps stay open because nobody read the paper here. Replacing them with paid-standard closure reasons would be false. `docs/methods/derivations.md` supplies local algebra and direct-sum proof, without asserting a read external source. |
| D6.8 | open | Cannot close with the selected-page wording tests alone. `mw-test --full tests/user_pages.rs` passes, but no complete corpus wording and permitted-name audit is implemented. |
| D6.12 | repaired | `mw-test --full tests/user_pages.rs` checks all Python __all__ entries, all JavaScript export-map names, C header names and the Go plain and scratch families. Missing C scratch queries, wasm N-d names, the Go README inventory and Python status map are added. The audit failed before these document repairs. |
| D7.4 | open | Cannot close with the three-family `spec_tolerance_audit` alone. It passes for Hartley, MDCT and Walsh. Other spec validation entries still lack explicit numeric limits with reasons and a matching test audit. |
| D7.11 | partly repaired | The completed polar campaign tested 62 mutants: 53 caught, 2 missed, 7 unviable and zero timeouts. The missed names are src/uncertainty.rs:85:36 (plus to minus) and :97:28 (greater than to greater than or equal). New tests in `tests/polar.rs` cover the largest covariance axis and positive-zero uncertainty bits. `docs/sverif/mutation.json`, written by `tools/sverif/mutation_summary.py`, records the initial campaign and the final targeted rerun: both missed mutants are now caught. The four other requested fault sites still need campaigns. |
| D7.12 | partly repaired | `cgo_agreement_does_not_double_the_oracle_limit` and the existing cgo replay cover the doubled-limit repair. PyO3 variance and frequency limits now equal Rust limits; all 3 replay tests pass. The wasm direct-variance replay now uses the Rust oracle limit, and its 313 groups pass. A complete all-family tolerance audit remains open with D7.4. |

The C and cgo bit test checks the same DFT family as the existing native
C-to-Rust bit test. It uses generated fresh inputs, not copied expected bits.
The native C program prints its own results. It does not create a fixture file.

The Python overflow input is the maximum value of C size_t. The signed integer
maximum can still have a valid next fast length in the C result type. It is not
a reliable C overflow input.

Post-check FURB109: repaired. The C-status matrix in
`python/tests/test_package.py` uses a tuple for its fixed cases.
`refurb python/tests/test_package.py` reported FURB109 before this change
and exits 0 after it. The cases and their error assertions are unchanged.
