Plan: add tools/gate_scope.py verbatim from the packet, insert the SCOPED block into tools/gate.sh after cd line, add a Rust test in tests/, add a CHANGELOG line, then run self-test and the one-blank-line proof.
- Proof: scoped run (temp perl blank line) GATE GREEN (SCOPED) in 126 s, 40 steps left out, no fallback. Removed temp commit. Next: amend msg, commit notes, final.
