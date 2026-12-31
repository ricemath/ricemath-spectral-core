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
| D5.7 | repaired | `wasm/tests/raw_fresh.mjs` and `wasm/tests/raw_surface.mjs` cover the three reachable Rust error classes and the null-pointer boundary. The existing JavaScript tests check exception code and argument. The core has three variants, so no fourth Rust variant can be induced. Full scalar and trig hostile-call coverage is not claimed. |
| D5.8 | repaired | `mw-test --full wasm/tests/raw_fresh.mjs wasm/tests/raw_surface.mjs` passes 76 tests. The added 20 tests compare nonzero variance with independently written defining coefficients for all ten array uncertainty families in f32 and f64. The generated trig replay covers nonzero Hartley uncertainty. Native fresh sums and the raw replays use the same family factors. |
| D5.11 | open | A public Go Write producer cannot be supplied by the Rust core: the core has no writer argument and its enum has three variants. `go/errors_test.go::TestTypedErrorsForFloat32AndFloat64` covers the reachable errors and the legacy Go Write type separately. The four-producer claim is unavailable. |
| D5.15 | open | A short Go slice gives C status 2, not status 4. `ptr` returns nil only for an empty slice, whose C length is also zero. Safe public wrappers cannot express a null pointer with positive length. `go/cgo/spectralcorecgo_test.go::TestCgoErrorTableForNaNZeroLengthOverflowAndShortOutput` passes for statuses 1 to 3. Status 4 remains a formatted error if the boundary ever supplies it. No synthetic status is called an induced C error. |
| D5.16 | repaired | `go test ./cgo -count=1` from `go/` passes. `TestFreshDftBitsMatchNativeC` builds `go/cgo/testdata/native_bits.c` and runs it in a separate process. Every fresh DFT component has the same bits through C and cgo, for f32 and f64, both directions and all norms. |
| D5.18 | repaired | `PYTHONPATH=python python3 -m unittest python.tests.test_package` passes. `ErrorTable.test_cross_binding_errors` checks the public overflow class, kind and name. `ErrorTable.test_c_status_matrix` induces C statuses 1, 2, 3 and 4, then checks their Python mapping. Status 5 is an internal unwind boundary, not a fourth Rust variant. No public Python call has a caller-owned output buffer or a null pointer argument. |
| D5.22 | repaired | The PyO3 package now registers all 23 transform and result families. `public_surface` fails on the declared base because dft_direct is absent, and passes after repair. `all_families_replay_and_nonzero_uncertainties` checks independent fresh real, tensor, mixed, frequency and polar points, generated trig sums, eleven nonzero uncertainty forms, exact value bits, inverse round trips and argument errors. All four replay tests pass. |
| D6.6 | open | For Cooley and Tukey 1965, Bluestein 1970 and Makhoul 1980: nobody read the paper here. No paper is fetched and the register keeps read = "none". `docs/methods/derivations.md` derives radix decomposition, chirp convolution, real kernels, tensor maps and polar propagation. It names direct-sum tests. This closes the derivation gap, not the unread-source finding. |
| D6.7 | open | The named-paper gaps stay open because nobody read the paper here. Replacing them with paid-standard closure reasons would be false. `docs/methods/derivations.md` supplies local algebra and direct-sum proof, without asserting a read external source. |
| D6.8 | open | Cannot close with the selected-page wording tests alone. `mw-test --full tests/user_pages.rs` passes, but no complete corpus wording and permitted-name audit is implemented. |
| D6.12 | repaired | `mw-test --full tests/user_pages.rs` checks all Python __all__ entries, all JavaScript export-map names, C header names and the Go plain and scratch families. Missing C scratch queries, wasm N-d names, the Go README inventory and Python status map are added. The audit failed before these document repairs. |
| D7.4 | partly repaired | Every validation entry in all 18 specs now states its numeric limit, reason and a source anchor. `tests/sverif.rs::spec_tolerance_audit` failed before these fields existed and passes after them. It checks each anchor against the test source and checks the three trig replay factors numerically. A complete comparison of every test constant with every applicable bound remains unfinished; source-anchor checks alone do not prove that stronger claim. |
| D7.11 | repaired | `python3 -I tools/sverif/defining_faults.py` catches five deliberate faults: FFT scale, rFFT scale, real-transform scale, identity instead of fftshift, and the polar real-component sign. It restores each source in a finally block and checks the restored tests. The generated docs/sverif/defining-faults.json names the failing tests. `tests/sverif.rs::five_definition_faults_are_caught` checks outcomes and source hashes. The earlier polar campaigns remain separate evidence. |
| D7.12 | partly repaired | The cgo and PyO3 repairs remain. The wasm MDCT example now uses its direct cosine definition and 64 epsilon times the sum of input magnitudes. It removes rounded expected values and the former 1e9 scale. Raw tensor sums use the native 16 epsilon factor and generated trig sums use native factors 64 or 8. `mw-test --full wasm/js/test.mjs wasm/tests/raw_fresh.mjs wasm/tests/raw_surface.mjs` checks these routes. A complete audit of all binding tolerance expressions remains unfinished. |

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

## Continued focused repair

The work packets at the start of this file are unchanged.
The fresh-point generator now adds 12 N-d and 12 mixed-axis points.
Their inputs come from the existing deterministic sample generator.
Their expected values come from high-precision line sums in the oracle.
The N-d rows also contain local numpy comparisons.
No expected value was typed or copied from a library result.

`raw_surface.mjs` reads array signatures from the local C header.
It checks both float widths at the memory boundary.
It replays the generated trig sums at the Rust factors.
It also checks plain value bits, zero spread and output sentinels.
The 56 raw tests complete in less than one second as a group.
The merge gate step runs both raw scripts.

The spec audit now visits every validation entry.
Each entry gives the current test limit and a short reason.
Each source anchor must still occur in the named test file.
These are regression limits for the tested input domains.
They are not error bounds for arbitrary lengths or data.
The three trig fixture factors retain their numeric comparison.
The stronger whole-test tolerance audit remains open.

The merged PyO3 tests pass: three tests in `python/pyo3/tests/replay.rs`.
That result does not close the missing public families.
The complete corpus wording and permitted-name audit remains open.
These are implementation gaps, not unavailable papers.
No complete result or new grade is claimed for this task.
The unread-paper findings retain the reason "nobody read the paper here".
The full gate was not run. Merge tests must prove its final result.

The added NaN sentinel check exposed a core defect in `rfft_u`.
Both raw float widths changed variance before they returned the x error.
The function now validates finite samples before it computes variance.
`tests/fourier.rs::rfft_u_rejects_nonfinite_before_writing_variance` checks
NaN and both infinities at every input position for f32 and f64.
It checks both output buffers and the exact error argument.
The raw regression failed before the repair and passes after it.
The generated number forms were refreshed through their generator.

## Current continuation boundary

The earlier work packets are unchanged. The current repair table supersedes
historical descriptions of the five-function PyO3 package.
The package now exposes all transform families and their available measured forms.
Scratch queries and the ctypes iterator helper are not transform families.
The PyO3 documentation states these limits and the result shapes.

D6.8 still needs a complete document corpus audit. It must cover prose and
permitted names, while it keeps historical verification evidence intact.
The current selected-page checks cannot prove that stronger statement.
D7.4 still needs a complete comparison of test expressions with each applicable
spec limit. Matching a source anchor is not sufficient proof.
D7.12 depends on that audit and must include every binding expression.
These are unfinished implementation repairs in this repository.
A continuation must finish these three checks and repair their counterexamples.
It must keep the original acceptance criteria and all current strict limits.
The unread papers remain open with the reason "nobody read the paper here".
The Go writer and safe-slice null-pointer requests retain their API reasons.
The merge tests must establish the full gate result.

## Python replay post-check repair

The 17 reported static-check findings in `python/pyo3/tests/families.py`
are repaired. The variance accumulator now stores real variance, imaginary
variance and covariance in a flat list. Real outputs use one entry per sample.
The basis list explicitly permits both real and complex samples.
The replay keeps the same cases, formulas, limits and error assertions.
The iterator changes remove the reported redundant comprehensions.
Unused table columns have underscore names. Fixed error cases use a tuple.

Before this repair, Pyright reports 11 errors, Vulture reports two unused
variables, and Refurb reports four findings. After this repair, each command
exits 0 with the file path above as its argument. The Python-folder Ruff check
and format check also pass.
`mw-test --full --manifest-path python/pyo3/Cargo.toml python/pyo3/tests/replay.rs`
passes all four tests, including `all_families_replay_and_nonzero_uncertainties`.
The tests complete in 0.20 seconds. The local run needs the installed Python
shared-library directory in `LD_LIBRARY_PATH`.
This repair does not close the audit gaps in the continuation boundary above.


## Scalar and binding audit continuation

The work packets above remain unchanged. No grade is assigned.
The D5.7 repair record now names both raw wasm test scripts.
The record test failed before that proof reference was added.

D7.12: three counterexamples are repaired. The cgo rFFT fixture replay
used 32 epsilon while the Rust value replay allows 16 epsilon.
The cgo polar replay used 64 epsilon. For f64 that exceeds 1e-14.
It now uses 32 epsilon. PyO3 polar used the largest expected component
to set every component limit. It now checks each component separately.
`tests/sverif.rs::binding_limit_counterexamples_stay_repaired` rejects
all three previous expressions through `tools/sverif/audit.mjs bindings`.
`tests/sverif/audits.mjs` checks widened limits and local helper traversal.

D7.4: the audit now visits 42 validation test groups and their local helpers.
It checks scalar scientific literals and simple numeric multipliers.
It retains the required reason fields and existing source anchors.
It does not prove arbitrary scale expressions or resolve every variable.
The full symbolic comparison remains open.

D6.8: `tests/user_pages.rs::document_corpus_has_no_machine_paths_or_branches`
visits the repository Markdown corpus, including new files.
It checks machine paths and development branch patterns.
It does not prove sentence simplicity or the permitted-person rule.
Those parts of the corpus audit remain open.
D7.12 still needs the complete all-family binding expression comparison.
The unread-paper findings retain "nobody read the paper here".
The merge tests own the full gate result.

Focused validation after these repairs: 74 verification tests, 12 page tests,
seven Node audit tests, 12 Fourier tests, four polar tests, 22 C export tests
and four PyO3 replay tests pass. The cgo fixture comparison passes for both
float widths. The Python replay passes its package Ruff check, format check,
Pyright, Vulture and Refurb. The bibliography check also passes.

## Owner decision: findings left to the next task

By owner decision, this task does not close D6.8, D7.4 and D7.12.
Each of them is open. The reason is the same for all three: the task
SPECTRALCORE-SVERIF-FIX-OPEN-FINDINGS-2 does them.

| Finding | State | Reason |
|---|---|---|
| D6.8 | open | The task SPECTRALCORE-SVERIF-FIX-OPEN-FINDINGS-2 does the complete corpus wording and permitted-name audit. |
| D7.4 | open | The task SPECTRALCORE-SVERIF-FIX-OPEN-FINDINGS-2 does the full comparison of test expressions with each spec limit. |
| D7.12 | open | The task SPECTRALCORE-SVERIF-FIX-OPEN-FINDINGS-2 does the all-family binding expression comparison. |

The table row "partly repaired" for D7.4 and D7.12 above is superseded by
this section. The unread-paper findings D6.6 and D6.7 stay open with the
reason "nobody read the paper here"; the bibliography keeps `read = "none"`.
