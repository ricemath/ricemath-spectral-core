Read the repository rules and verification findings first.
Reproduce the retained Go lint and language coverage failures with focused checks.
Repair the implementation and evidence within the allowed scope.
Run focused tests with mw-test; leave the whole gate to merge tests as required.
The language coverage regression fails (3 pass, 1 fail). Its assertion hides stderr; inspect the checker directly, retain strict coverage, and verify the existing fixed-command Go replay.
Removed the obsolete Python *_u coverage exception; the coverage test now passes. The verification suite passes all 74 tests. The page audit reveals an additional C documentation gap for the merged ratio exports; update that inventory next.
