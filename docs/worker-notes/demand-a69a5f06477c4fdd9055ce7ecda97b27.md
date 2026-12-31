I will reproduce the PHP install-page failure with focused tests.
I will read the repository rules and keep the fix within the install-text task.
I will preserve generated fixtures and use the declared focused test runner.
I will record test results and any remaining gate work here.
Reproduced the PHP page failure: the old assertion rejects the documented Composer command. Updated it to require the command before a conditional source fallback; added PHP to the Rust install-order check. mw-test routes PHP into Cargo and fails on --collect-only, so PHP checks will run directly and Rust checks through mw-test --full.
The three Rust registry-install tests pass through mw-test --full. The updated PHP assertion passes, but its examples need the local C shared library; building that prerequisite offline before rerunning all focused PHP scripts. PHP syntax and diff whitespace checks pass.
Complete: PHP coverage, errors, loader, page (two examples), and replay (261 rows) pass with the offline C build. All PHP syntax checks, generated PHP consistency, Rust formatting, whitespace checks, and all three registry-install Rust tests pass. The whole gate remains for merge tests, as required by the run instructions.
