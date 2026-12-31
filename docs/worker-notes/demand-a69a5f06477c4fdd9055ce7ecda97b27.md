I will reproduce the PHP install-page failure with focused tests.
I will read the repository rules and keep the fix within the install-text task.
I will preserve generated fixtures and use the declared focused test runner.
I will record test results and any remaining gate work here.
Reproduced the PHP page failure: the old assertion rejects the documented Composer command. Updated it to require the command before a conditional source fallback; added PHP to the Rust install-order check. mw-test routes PHP into Cargo and fails on --collect-only, so PHP checks will run directly and Rust checks through mw-test --full.
