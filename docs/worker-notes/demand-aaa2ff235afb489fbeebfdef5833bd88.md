Read the plan and repository rules before changing the retained implementation.
Check the reported NOTICE mismatch and the notice check that rejects it.
Make the smallest permitted correction and run focused checks.
Do not run the whole gate; report verification limits.
Reproduced the review failure: NOTICE and go/NOTICE differ at byte 129, line 5. Copied the canonical notice to the Go copy named in the retained finding and allowed scope; no algorithm changes are needed.
The third-party notice check and exact NOTICE comparison now pass. Parts and gate-scope self-tests pass. mw-test cannot run this Rust selection because it sends Cargo the unsupported --collect-only option; running the focused Cargo test directly.
Finished: Go TestLicenceFilesEqualTheRoot passes (0.006s); all four focused Blood gate Rust tests pass. The notice generator check, exact copy comparison, parts check, gate-scope self-test and diff whitespace check pass. The full gate, broader workspace tests, native Blood execution, coverage and unrelated generator/page/lint steps were not run: this review correction changes only notice prose and session rules reserve whole-gate verification for merge tests.
