Read the repository plan and rules before changing the retained implementation.
Reproduce the binding coverage failures with focused tests.
Fix only number-form coverage integration and preserve existing function results.
Record focused acceptance evidence; leave the full gate to merge tests.
The base has JavaScript and COBOL fixes. Python coverage still requires absent ratio and i64 names; add explicit documented-reason and plain-C-name checks. mw-test currently selects zero tests or passes an unsupported Cargo option; use focused commands if this persists.
Python package tests pass (21 tests, including coverage and fixtures). The mw-test adapter rejects Cargo --collect-only and collects zero tests; direct focused runners provide evidence. C forms, COBOL, JavaScript and lint checks are running.
C boundary and form tests pass (35 tests); language coverage passes (4 Rust tests and 78 C functions across 13 languages). COBOL native fixture regression passes in 42 seconds; JavaScript replay passes 317 groups. Cargo fmt, workspace clippy, lint standard and Ruff pass.
