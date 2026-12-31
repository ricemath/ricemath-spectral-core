Read the repository plan and rules before changing the retained implementation.
Reproduce the binding coverage failures with focused tests.
Fix only number-form coverage integration and preserve existing function results.
Record focused acceptance evidence; leave the full gate to merge tests.
The base has JavaScript and COBOL fixes. Python coverage still requires absent ratio and i64 names; add explicit documented-reason and plain-C-name checks. mw-test currently selects zero tests or passes an unsupported Cargo option; use focused commands if this persists.
