# Worker notes for demand-3aa53a5ef51a4e7c871c7cd220f1b45f
Task: SPECTRALCORE-BLOOD-9-FASTER-CODE-WITH-BLOOD-FEATURES-1 (Add offline Blood benchmarks and compile them in the Blood gate step).
Plan:
1. Read PLAN.md, blood guides, existing blood/ workspace, examples/blood_table.rs, blood/README.md, and tools/gate.d/*blood*.
2. Design and add blood/bench/ workspace member covering up to 40 most-used public computing functions with fixed inputs from examples/blood_table.rs, and document any omissions in blood/PERFORMANCE.md.
3. Update the Blood gate step in tools/gate.d/ to compile blood/bench/ with `blood check` offline and preserve forbidden-linkage and missing-blood checks.
4. Run `python3 -I tools/parts.py --write`, `cargo test --workspace --offline -j 2 --no-fail-fast`, individual Blood/generator/page/coverage/lint checks, and verify all criteria.
- 2027-01-02T07:29:50Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-3aa53a5ef51a4e7c871c7cd220f1b45f.md.
- Turn 8-9: Added blood/bench/ (package.blood + 6 benchmark modules with 40 bench_* functions), updated blood/workspace.blood, wrote blood/PERFORMANCE.md, updated tools/gate.d/70-blood.sh. Next: run parts.py --write and test 70-blood.sh.
- Turn 11: Fixed 21 untyped_literal float array suffixes (`f64`) in blood/bench/*.blood. Next: re-run tools/gate.d/70-blood.sh and verify blood check + lint + tests + replay.
- Turn 13: Replaced `_ => 0u64` catch-all with explicit `Error` variant arms in blood/bench/*.blood to satisfy `blood lint` (`silent_catch`). Next: re-run 70-blood.sh.
- 2027-01-02T07:33:23Z launcher: no commit for 61 s; 304 s elapsed. Files changed so far: blood/PERFORMANCE.md, blood/bench/axes_bench.blood, blood/bench/dft_bench.blood, blood/bench/fourier_bench.blood, blood/bench/mixed_bench.blood, blood/bench/package.blood, blood/bench/realn_bench.blood, blood/bench/trig_bench.blood, blood/workspace.blood, docs/worker-notes/demand-3aa53a5ef51a4e7c871c7cd220f1b45f.md, tools/gate.d/70-blood.sh.
