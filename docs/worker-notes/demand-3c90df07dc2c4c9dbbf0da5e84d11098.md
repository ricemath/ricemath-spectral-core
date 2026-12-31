I will continue the C number forms implementation and resolve the retained JavaScript coverage finding.
I will read the plan and source rules, then reproduce the finding with a focused test.
I will keep the existing C API behavior and generated-file rules.
I will run focused checks through mw-test and record evidence for each criterion.
The first focused Node run found a missing local wasm artifact. The retained failure is in export classification; the language page already records both deferred forms. I will build the artifact and make the check enforce those reasons while checking plain names.
The rebuilt wasm reproduced `no JavaScript name for rfft_i64`. The coverage check now requires the recorded reason for each deferred suffix and still requires the plain wasm export, JavaScript function, and type. Focused Node and C form tests are running.
Node replay passes all 317 groups. Formatting, workspace clippy with warnings denied, lint checks, and both generators pass. The language checker found two stale COBOL exceptions: the merged COBOL call declarations now carry these forms. I will remove those stale rows. mw-test cannot discover the C Rust tests by file path; I am checking its supported focused invocation.
