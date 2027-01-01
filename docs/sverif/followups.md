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

Independent recheck: 2027-01-01. Current grade: B.
The packets above are retained unchanged as historical plans.
This record replaces the earlier repair claims and continuation states.
Only F4 remains open. All its open statements retain grade B.
The full gate belongs to merge tests and has not run here.

| Finding | State | Proof or reason |
|---|---|---|
| F1 | repaired | `tests/sverif.rs::cgo_exports_the_whole_c_header` passes. The C header inventory is complete in cgo. |
| F2 | repaired | `capi/tests/example.c` and `capi/tests/smoke.c` compile against the release static C library and exit 0. Both call real-axis and trig families. |
| F3 | repaired | `tests/sverif.rs::a_result_beyond_the_float_range_is_an_error` passes without ignore. It rejects the prior nonfinite successful result. |
| F4 | open | Grade B. D5.11, D5.15, D6.6, D6.7 and D6.8 remain open for the API, source and wording limits below. |
| F5 | repaired | `tests/sverif.rs::error_write_can_be_reached_from_a_public_call` checks the three-variant enum and a public Length call. Write is absent by the recorded owner choice. |
| F6 | repaired | `tests/package_tested_as_shipped.rs::local_temporary_directory_is_isolated` passes. It runs the package replay below a repository-local temporary directory. |
| D4.20 | repaired | `tests/sverif.rs::polar_sampling_remainder` and `fourier_variance_agrees_with_twenty_thousand_draws` pass with their stated bounds. |
| D4.21 | repaired | `tests/sverif.rs::all_scratch_contents_are_irrelevant` passes for all 19 scratch-taking functions and both widths. |
| D4.22 | repaired | `tests/sverif.rs::native_wasm_bits` passes. `wasm/js/test.mjs` independently checks the same digest after an offline wasm build. |
| D5.4 | repaired | `an_induced_panic_becomes_internal_status_and_detail` passes in the C library. It checks status 5, detail text and a null detail pointer through the shared finish handler. `capi/tests/exports.rs::unwind_boundary` checks that the exports use that handler. |
| D5.5 | repaired | `mw-test --full -p ricemath-spectral-core-capi capi/tests/exports.rs`: 22 pass. Fresh DFT, real, rFFT and polar checks compare the oracle and native Rust bits in both widths. |
| D5.7 | repaired | `mw-test --full wasm/tests/raw_fresh.mjs wasm/tests/raw_surface.mjs` passes 76 tests. They cover three reachable core error classes and null pointers in both widths. The JavaScript replay checks exception code and argument. Write is absent from the core enum. |
| D5.8 | repaired | `mw-test --full wasm/tests/raw_fresh.mjs wasm/tests/raw_surface.mjs`: 76 pass. Fresh tensor, mixed and trig values and ten nonzero defining-variance families cover both widths at native limits. |
| D5.11 | open | `go/errors_test.go::TestTypedErrorsForFloat32AndFloat64` passes for reachable classes and argument names. The Go Write type has no public producer. `src/error.rs` has only InvalidInput, Length and Overflow. Synthetic construction is not a public-call proof. |
| D5.15 | open | `go/cgo/spectralcorecgo_test.go::TestCgoErrorTableForNaNZeroLengthOverflowAndShortOutput` passes. Short output gives status 2. `go/cgo/spectralcorecgo.go::ptr` returns nil only for an empty slice, paired with length zero. A safe wrapper cannot induce status 4. |
| D5.16 | repaired | `go test -count=1 -timeout 60s ./cgo` passes. TestFreshDftBitsMatchNativeC compares fresh DFT bits with a separate native C process in both widths. |
| D5.18 | repaired | `python.tests.test_package.ErrorTable` passes in the 22-test Python replay. It checks reachable public errors and C boundary statuses 1 through 4. |
| D5.22 | repaired | `mw-test --full --manifest-path python/pyo3/Cargo.toml python/pyo3/tests/replay.rs`: all four tests pass. `public_surface` checks all 23 families. Fresh values, nonzero uncertainties, exact value bits, zero spread, inverse calls and error names pass. |
| D6.6 | open | `python3 -I tools/bibliography.py --check` passes the register check. Named papers remain unread in the bibliography. `docs/methods/derivations.md` gives local algebra, but it does not prove that an external source was read. This source limit stays open. |
| D6.7 | open | The joined `docs/missing-citations.txt` and `docs/bibliography/first-gaps.txt` still contain unread-paper and unnamed-source gaps. They are not paid-standard-only cases. Replacing those reasons would give false evidence. |
| D6.8 | open | `node tools/sverif/audit.mjs documents` passes path and explicit attribution checks. It still reports long prose in AGENTS.md, shared frames, immutable plans, user pages and Rust API comments. It cannot establish full controlled-language or personal-name conformance. |
| D6.12 | repaired | `tests/user_pages.rs::binding_pages_cover_functions_and_error_maps` passes. It checks the C header, Python and JavaScript export inventories, Go families and their page error maps. |
| D7.4 | repaired | `node tools/sverif/audit.mjs limits` -> `limits: 43 checked`. The regression suite rejects wider constants, reversed comparisons, unresolved arithmetic and incorrect helper substitution. This is a bounded audit of the declared spec tests. |
| D7.11 | repaired | The five-fault runner caught FFT scale, rFFT scale, real-transform scale, identity shift and polar sign faults. It restored the sources and passed its final baseline. `python3 -I tools/sverif/defining_faults.py --check` verifies all five source hashes and catches. Polar campaign counts remain in mutation.json. |
| D7.12 | repaired | `node tools/sverif/audit.mjs bindings` -> `bindings: 177 checked`. The 32 Node regressions include Ada, Excel, PyO3, COBOL, Python and R custom bounds. Unknown near coefficients and extra scale multipliers fail. This result does not prove every future expression form. |

## Open work

- D5.11, grade B: retain the unreachable Go writer case as an API limit.
  A constructed WriteError is not a public-call producer.
- D5.15, grade B: retain the safe-slice null-pointer case as an API limit.
  Short slices produce length errors. Positive-length null pointers are not exposed.
- D6.6 and D6.7, grade B: supply and read permitted sources for the citation gaps.
  Named papers are unread. No paid-standard-only reason may replace that fact.
  Local algebra and a passing register check do not prove a read citation.
- D6.8, grade B: complete wording and name review within the owner rules.
  The document audit still reports long prose, including editable pages.
  Preserve immutable plans and shared frames. Keep audit limitations explicit.

No new work packet is authored here. These are observed limits, not changed plans.
The numeric, binding, mutation and PyO3 gaps are closed within the reported domains.
See report.md for the focused command results and final grade footer.
