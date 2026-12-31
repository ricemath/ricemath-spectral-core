Review the independent-check findings against the merged implementation.
Repair remaining gaps with focused regression tests and accurate follow-up evidence.
Keep unread-paper findings open and use local derivations and direct sums.
Run focused checks through mw-test; leave the full gate to merge tests.
The graph index is empty, so local source reads are used. A mixed-package mw-test call selected the wrong package; focused root tests now run separately. Next: exercise the C panic handler and remaining fresh families.
- 2026-12-31T18:02:22Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: capi/src/lib.rs, capi/tests/exports.rs, docs/worker-notes/demand-e7e85acc7da64cd084a31acf585b867d.md, tests/user_pages.rs.
The new derivation test failed on the absent document. Added local radix, chirp, real-kernel, tensor and polar derivations without claiming any paper was read. Added C rFFT/polar oracle and native-bit tests, plus missing binding-page entries.
The C tests needed an explicit rFFT import; fixed it. The binding-page test found that the Python page did not give its C status map. Added that map. A local cargo-mutants campaign now targets polar with only polar and sverif tests.
The C panic unit test and all 22 export tests pass. Strengthened the binding-page audit to derive Python and JavaScript names from their export tables. The local wasm target is building for both-width raw replay.
The mutation campaign exposed a missed change from the largest covariance eigenvalue to the smaller one. Added an anisotropic and correlated boundary regression; no transform code change is needed. Raw wasm replay now checks FFT, rFFT and every real kind for both widths and error detail/output preservation.
The export-derived page audit now passes. Raw wasm zero-length checks correctly expect C status 2 (Length), not status 1. The campaign is still running; only structured outcomes will be used for its evidence.
The targeted rerun caught the covariance-eigenvalue mutant that the initial tests missed. All 12 raw wasm checks pass. Added a separate gate part for those checks; the full gate is still reserved for merge tests. No grade or external-source read claim is added.
The existing wasm replay passes 313 groups after tightening direct-variance comparison to the Rust oracle limit. Tightened PyO3 variance and frequency limits too. The full PyO3 surface, corpus wording audit and complete spec/binding tolerance audit remain unfinished and will be reported as such.
