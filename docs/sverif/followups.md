KEY_TAIL: SVERIF-FIX-R2-1-ERROR-WRITE-REACHABLE
TITLE: Spectralcore SVERIF fix R2 1: Error::Write is reachable from a public call
SIZE: m
DEPENDS_ON: none
TEXT: Finding F5 (grade B, statement D3.24). No public function builds Error::Write. Turn on the ignored test `error_write_can_be_reached_from_a_public_call` in tests/sverif.rs: either a public call returns Error::Write, or the variant is removed from the public error type, with the owner's choice stated in the row. Files it may change: src/error.rs, src/lib.rs, tests/sverif.rs, docs/sverif/report.md. Pass when: `cargo test --offline --test sverif` passes with no ignored test for F5 and `tools/gate.sh` exits 0 with last line GATE GREEN.
CRITERIA:
1. Given the public API, when a call fails in a way that maps to Error::Write, then the call returns Error::Write (tests/sverif.rs, error_write_can_be_reached_from_a_public_call).
2. Given each Error variant, when its Display text is checked, then the text matches the existing test (tests/sverif.rs, each_error_variant_is_reached_and_its_text_is_checked).
3. Given the head, when `cargo test --offline --test sverif` runs, then it has no ignored test for F5.

KEY_TAIL: SVERIF-FIX-R2-2-SKIPPED-STATEMENTS-TESTS
TITLE: Spectralcore SVERIF fix R2 2: check the statements that are still SKIPPED
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 (grade B). The statements of docs/sverif/report.md marked SKIPPED (D1.2, D1.3, D1.6 to D1.11, D3.1, D3.15, D4.14 to D4.23, D5.x, D6.x, D7.x) have no proof. No test is ignored for F4. Check them in groups by document section, with an oracle digit, an upstream call or a command and its output, and mark each yes, no or SKIPPED with the reason. Files it may change: docs/sverif/report.md, tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the statements D1.2 to D1.11, when each is checked, then the report row holds a yes, no or SKIPPED result with evidence (docs/sverif/report.md).
2. Given the statements D4.14 to D4.23, when each is checked, then the report row holds the evidence and a failing check has an ignored test (tests/sverif.rs).
3. Given the statements D5, D6 and D7, when each is checked, then no row says "time limit of the row" (docs/sverif/report.md).
4. Given the head, when `cargo test --offline --test sverif` runs, then every test that is not ignored passes.
