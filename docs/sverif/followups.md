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
