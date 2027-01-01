Read the repository rules and verification findings first.
Reproduce the retained Go lint and language coverage failures with focused checks.
Repair the implementation and evidence within the allowed scope.
Run focused tests with mw-test; leave the whole gate to merge tests as required.
The language coverage regression fails (3 pass, 1 fail). Its assertion hides stderr; inspect the checker directly, retain strict coverage, and verify the existing fixed-command Go replay.
Removed the obsolete Python *_u coverage exception; the coverage test now passes. The verification suite passes all 74 tests. The page audit reveals an additional C documentation gap for the merged ratio exports; update that inventory next.
The retained Go lint check exits 0 with 0 issues. Added the missing C N-d number-form names after the page test failed; rerun the 90 focused Rust checks. All seven Node audit tests pass.
Both page omissions are repaired (C number forms and Python Polar). All 16 coverage/page tests and 74 verification tests pass; Go lint reports 0 issues. Condensed duplicate repair prose to retain the task line budget.
Final checks: 90 focused Rust tests and seven Node audit tests pass, with no ignored cases. Go cgo lint reports 0 issues; Rust formatting, lint standard and whitespace checks pass. The full gate is left to merge tests by instruction. All retained review repairs are written.
