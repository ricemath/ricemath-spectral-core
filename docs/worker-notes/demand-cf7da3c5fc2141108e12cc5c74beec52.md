Plan: standalone crate python/pyo3 (own workspace, pyo3 0.30 from offline cache) wrapping fft/rfft/irfft/next_fast_len/fftfreq with std_dev; tests/replay.rs replays tests/fixtures/values.tsv via embedded Python; gate step builds+tests offline.
Done: crate, tests pass, gate step, provenance, report. Running gate.
NOTICE regenerated (pyo3 deps), go/NOTICE copied; rerunning gate
- 2026-12-27T09:52:42Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: NOTICE, PROVENANCE.md, docs/sverif/report.md, docs/worker-notes/demand-cf7da3c5fc2141108e12cc5c74beec52.md, go/NOTICE, python/pyo3/.gitignore, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/pyo3/tests/replay.rs, tools/gate.sh.
