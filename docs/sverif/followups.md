KEY_TAIL: SVERIF-FIX-R3-1-CORE-PROOFS
TITLE: Spectralcore SVERIF fix R3 1: finish core property proofs
SIZE: m
DEPENDS_ON: none
TEXT: F4 (grade B), D4.20, D4.21 and D4.22. No ignored test to turn on. Add a polar sampling check with a justified first-order remainder bound, cover every scratch-taking entry point, and compare native and wasm result bits. Preserve the existing linear Monte Carlo check. Files it may change: tests/sverif.rs, wasm/js/test.mjs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given polar inputs far from and near the uncertainty boundary, when a fixed-seed sampling check runs, then observed errors satisfy a stated remainder bound (tests/sverif.rs, polar_sampling_remainder).
2. Given each scratch-taking public function, when scratch starts with zero, finite or NaN values, then outputs have equal bits (tests/sverif.rs, all_scratch_contents_are_irrelevant).
3. Given identical inputs and operations, when native and wasm results are compared, then every result bit agrees for both float types (tests/sverif.rs and wasm/js/test.mjs, native_wasm_bits).

KEY_TAIL: SVERIF-FIX-R3-2-C-WASM-REPLAY
TITLE: Spectralcore SVERIF fix R3 2: complete C and wasm replay evidence
SIZE: m
DEPENDS_ON: none
TEXT: F4 (grade B), D5.4, D5.5, D5.7 and D5.8. No ignored test to turn on. Check the generated C unwind boundary, fresh oracle values and the two wasm float routes. Check the three remaining Rust variants and separate C boundary statuses; Write was removed by the owner choice. Files it may change: capi/tests/exports.rs, wasm/js/test.mjs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given C exports, when the unwind-boundary audit and controlled panic check run, then no tested panic crosses the C boundary and the report states the audit coverage (capi/tests/exports.rs, unwind_boundary).
2. Given twenty fresh points per requested family, when C replay runs, then values match the oracle within the existing route tolerance (capi/tests/exports.rs, fresh_families).
3. Given f32 and f64 wasm exports and bad inputs, when replay runs, then values agree with C and reachable errors retain their class and argument (wasm/js/test.mjs, float_routes_and_errors).

KEY_TAIL: SVERIF-FIX-R3-3-BINDING-COMPARISONS
TITLE: Spectralcore SVERIF fix R3 3: compare binding values and errors
SIZE: m
DEPENDS_ON: none
TEXT: F4 (grade B), D5.11, D5.13, D5.15, D5.16, D5.18, D5.19, D5.20, D5.21 and D7.12. No ignored test to turn on. Reuse one generated fresh-input set across the bindings. Document unavailable caller-buffer cases and the Python float route. Do not infer equal bits from a tolerance check. Files it may change: go/cgo/spectralcorecgo_test.go, go/errors_test.go, python/tests/test_package.py, python/README.md, capi/tests/exports.rs, wasm/js/test.mjs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests and binding documentation only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given ten fresh points per family, when C, wasm, Go cgo and Python replay them, then all values match the oracle and library-backed results have equal bits where representable (binding replay tests in the named test files, fresh_cross_binding_values).
2. Given NaN, zero length, overflow and short caller buffers where exposed, when each binding is called, then the error table records the actual class and argument or a documented unavailable case (binding replay tests, cross_binding_errors).
3. Given Go float32/float64 and Python's documented float route, when fresh values and typed errors are checked, then the report has evidence for D5.11, D5.13, D5.15, D5.18 and D5.19 (Go and Python tests, fresh_values_and_errors).
4. Given each fixture family, when binding tolerances are compared with Rust, then no oracle limit is wider and cgo/native comparisons assert the required bits (go/cgo/spectralcorecgo_test.go and python/tests/test_package.py, binding_tolerance_audit).

KEY_TAIL: SVERIF-FIX-R3-4-DOCS-AND-CITATIONS
TITLE: Spectralcore SVERIF fix R3 4: close documentation and citation gaps
SIZE: m
DEPENDS_ON: none
TEXT: F4 (grade B), D1.8 and D6.2 to D6.12. No ignored test to turn on. Retain the scope decisions and update the scope inventory, stale plan status, public function list, doc examples, units, float rules, error guarantees and independence assumptions. Use only permitted sources for citations and derivations. Do not add an API to satisfy an upstream inventory. Files it may change: PLAN.md, README.md, CHANGELOG.md, src/, docs/bibliography/functions.toml, docs/bibliography/first-gaps.txt, docs/missing-citations.txt, docs/methods/, docs/go.md, docs/c-api.md, go/README.md, wasm/js/README.md, python/README.md, docs/sverif/report.md. Limits: documentation only; no implementation change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the public API, when doc tests and the documentation audit run, then each public function has a tested example, units, a float rule, errors, output guarantees and uncertainty assumptions where applicable (Rust doc tests and tests/user_pages.rs, public_function_docs).
2. Given the bibliography and gap lists, when `python3 -I tools/bibliography.py --check` and the source audit run, then each formula has a permitted read source or a complete permitted derivation and gap entries obey the owner rule (bibliography command and docs/sverif/report.md).
3. Given the local upstream inventory and implemented surface, when the scope and binding pages are audited, then they list every supported function, explicit exclusions and error mappings with current plan status (tests/user_pages.rs, scope_and_binding_docs).
4. Given repository documents, when the language and permitted-name audit runs, then each reported violation is corrected and the report records the coverage (tests/user_pages.rs, document_wording).

KEY_TAIL: SVERIF-FIX-R3-5-FIXTURES-AND-TEST-RULES
TITLE: Spectralcore SVERIF fix R3 5: close fixture and gate test gaps
SIZE: m
DEPENDS_ON: none
TEXT: F4 and F6 (grade B), D7.2, D7.4, D7.7 and D7.8. No ignored test to turn on. Generate missing Hartley, MDCT and Walsh fixtures through the oracle, state justified tolerance limits, assert expected values in acceptance-only tests and add required cfg(test) attributes. Make package replay independent of temporary-directory placement. Never hand-edit fixture values. Files it may change: tools/oracle/gen_fixtures.py, tests/fixtures/, spec/hartley.yaml, spec/mdct.yaml, spec/walsh_hadamard.yaml, tests/sverif.rs, tests/trig.rs, tests/user_pages.rs, tests/package_tested_as_shipped.rs, tools/gate.sh, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given missing transform fixture families, when the oracle generates and Rust replays them, then f32, f64 and specified error cases pass (tests/trig.rs, generated_trig_fixtures; tools/check_fixtures.py).
2. Given test constants and spec limits, when the tolerance audit runs, then every named spec has an explicit justified limit and no test exceeds it (tests/sverif.rs, spec_tolerance_audit).
3. Given acceptance-only cases and test helpers, when the Rust tests and lint checks run, then cases assert expected values and helpers have cfg(test) (tests/sverif.rs, tests/user_pages.rs and tools/lint/check_lints.py).
4. Given a temporary directory inside the checkout, when package replay runs, then the unpacked crate builds independently and runs its tests (tests/package_tested_as_shipped.rs, local_temporary_directory_is_isolated).

KEY_TAIL: SVERIF-FIX-R3-6-PYO3-BINDING
TITLE: Spectralcore SVERIF fix R3 6: supply the missing PyO3 binding
SIZE: m
DEPENDS_ON: none
TEXT: F4 (grade B), D5.22. No ignored test to turn on. The done bar includes PyO3; the ctypes package does not meet it. Add the binding over the existing Rust API and reuse generated fixture inputs. Keep this work in the Python binding folder and preserve the ctypes API. Files it may change: python/pyo3/, tools/gate.sh, PROVENANCE.md, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the public transform families, when the PyO3 package is imported and its surface test runs, then the promised values, uncertainties and error classes are callable (python/pyo3/tests/replay.rs, public_surface).
2. Given generated fixtures and invalid inputs, when the PyO3 replay runs, then values meet Rust tolerances and errors retain the argument name (python/pyo3/tests/replay.rs, fixtures_and_errors).
3. Given the PyO3 package, when the offline project gate runs, then it builds the package and runs its surface and fixture replays without publishing (tools/gate.sh and python/pyo3/tests/replay.rs).
