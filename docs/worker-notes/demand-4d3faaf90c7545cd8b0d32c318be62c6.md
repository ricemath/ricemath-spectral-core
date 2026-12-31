I will read the plan and the lint baseline before I edit code.
I will correct exceptions in whole files and keep public behavior unchanged.
I will lower counts through my own baseline part.
I will run focused tests, formatting, Clippy, and the lint checker.
The baseline has six exceptions. Two are required float roundings. I will replace the example's test-only reader with checked parsing and keep fixtures unchanged.
The new reader tests first failed because the reader was missing. I added checked parsing and removed both example exceptions. Focused tests and Clippy are running.
The reader tests pass and the report hash is unchanged. Clippy requested an equality assertion in one new test; I corrected it. I will convert the XLL include fragments to private headers to remove its two exceptions.
The XLL lint failed on both .c includes without suppression, as expected. Both fragments are now guarded headers. The baseline is down from six to two required rounding exceptions. The declared gate and workspace tests are running.
The baseline comparison proves six to two with no increase, and lint self-tests pass. Workspace tests found that existing lint-script test stubs cannot find python3 under their isolated PATH. I will check that test harness before the gate reaches it.
The package includes examples, so the new integration test also works in the shipped crate. The gate hit a read-only tool cache. I will use a writable cache and native utilities for the retry; no lint checks will change.
Native utilities fixed all four existing lint-script tests without a code change. The gate retry uses XDG_CACHE_HOME under target/. The new tests complete in less than one second.
All workspace tests and doctests pass with native utilities, including plain_api::the_plain_calls_and_their_bits_are_unchanged. The gate retry passed Go lint with the writable cache. I will also run the gate's XLL block directly.
All language lint checks in the gate retry pass. The XLL cross-build passes with -Werror. The gate continues through bindings and packaging; no further code changes are needed.
- 2026-12-31T08:14:03Z launcher: no commit for 60 s; 394 s elapsed. Files changed so far: CHANGELOG.d/lint-exceptions.md, docs/excel-xll.md, docs/worker-notes/demand-4d3faaf90c7545cd8b0d32c318be62c6.md, examples/support/fixture_reader.rs, examples/validation_report.rs, excel-xll/tests/docs.h, excel-xll/tests/harness.c, excel-xll/tests/replay.h, tests/lint_fixture_reader.rs, tools/lint/baseline.d/lint-exceptions.txt.
The gate continues at: C# package: dotnet build, dotnet format, console tests. The XLL replay passed with 261 rows and zero differences.
The gate continues at: cargo test. The XLL replay passed with 261 rows and zero differences.
The gate continues at: package test: the crate package as a user gets it, with no python3, node or git. The XLL replay passed with 261 rows and zero differences.
The gate continues at: cargo test --no-default-features (no_std mode on the host). The XLL replay passed with 261 rows and zero differences.
The gate continues at: Excel: eslint (typescript-eslint strict) and prettier --check. The XLL replay passed with 261 rows and zero differences.
The gate passed 222 shipped-crate tests, validation-report equality, no_std tests, and docs. It stopped at Excel because the native Node binary lacks TypeScript support. I will check the existing Node choices without changing code or checks.
The gate retry uses the installed TypeScript-capable Node and continues at: Lint of the other languages (tools/lint.sh).
The gate retry uses the installed TypeScript-capable Node and continues at: C lint v1.
The gate retry uses the installed TypeScript-capable Node and continues at: Python wheel: the licence files and NOTICE of the wheel equal the root files.
The gate retry uses the installed TypeScript-capable Node and continues at: C# package: dotnet build, dotnet format, console tests.
The gate retry uses the installed TypeScript-capable Node and continues at: cargo test.
The gate retry uses the installed TypeScript-capable Node and continues at: package test: the crate package as a user gets it, with no python3, node or git.
The gate retry uses the installed TypeScript-capable Node and continues at: Excel: tsc --strict --noEmit.
The gate retry uses the installed TypeScript-capable Node and continues at: Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x.
The gate retry uses the installed TypeScript-capable Node and continues at: Ada: AUnit tests for Float and Long_Float.
The gate retry uses the installed TypeScript-capable Node and continues at: Perl: tests under prove.
The gate retry uses the installed TypeScript-capable Node and continues at: XLL: clang-tidy and cppcheck.
The gate retry uses the installed TypeScript-capable Node and continues at: PyO3 binding: build the package and run its surface and fixture replays (no publish).
The gate retry uses the installed TypeScript-capable Node and continues at: Swift package tests.
The gate passed all Excel tests, Go cross-builds, Ada, Fortran, Perl, XLL, MATLAB, PyO3, Kotlin, and PHP. All 14 Swift tests passed, but its gate rejects user-cache access warnings. I will check writable Swift configuration options.
The gate retry uses writable Swift cache, configuration and security paths. Current check: Lint of the other languages (tools/lint.sh).
The gate retry uses writable Swift cache, configuration and security paths. Current check: COBOL binding: GnuCOBOL 3 or later, copybooks, fixtures and C results.
The gate retry uses writable Swift cache, configuration and security paths. Current check: Java package: javac -Xlint:all -Werror, tests, javadoc -Xdoclint:all.
The gate retry uses writable Swift cache, configuration and security paths. Current check: C# package: dotnet pack, then the replay against the package only.
The gate retry uses writable Swift cache, configuration and security paths. Current check: cargo test.
The gate retry uses writable Swift cache, configuration and security paths. Current check: cargo test.
The gate retry uses writable Swift cache, configuration and security paths. Current check: Go: tests with the race detector, benchmarks once.
The gate retry uses writable Swift cache, configuration and security paths. Current check: XLL: capi static library (windows-gnu).
The gate retry uses writable Swift cache, configuration and security paths. Current check: MATLAB: MEX gateway C lint.
The gate retry uses writable Swift cache, configuration and security paths. Current check: Swift package tests.
Finished: the full tools/gate.sh exits 0 and ends with GATE GREEN. It used native utilities, the installed TypeScript-capable Node, and writable tool caches. Four exceptions are removed; the two required float roundings remain. Public result-bit tests and all 261 XLL replay rows pass unchanged.
