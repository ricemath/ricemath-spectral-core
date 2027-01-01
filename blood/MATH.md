# Private trigonometric kernels and reduction

These seven modules port the plain paths of libm 0.2.16. Cargo.lock selects that source.
Each helper is private. The source notices remain in each module. NOTICE has the MIT text.
The source decimal constants and operation order remain unchanged.

The large reducer accepts positive 24-bit chunks. It uses the full 690-entry table.
The supported exponent range is -24 through 16360. The native f64 entry needs -23 through 1000.
Within this range, each scaling factor is a normal, exact power of two.
The floor operand is nonnegative and below the i64 limit. Conversion to i64 and back
therefore gives the same floor value. These specializations preserve the reducer operations.
The other helpers keep their libm input preconditions. Trig callers bypass reduction below
pi/4. They return tiny sine inputs, including negative zero, before calling the kernel.

## Exact replay

Run the Blood step from the repository root. It is tools/gate.d/70-blood.sh.
The step alone checks, tests, lints, builds and replays Blood. Every compiler call is offline,
uses the pinned toolchain, has an 8 GiB virtual-memory limit and runs at nice level 10.

The Rust example reads locked Cargo metadata and passes it to tools/blood_reference.py.
That tool locates the locked source and prepares the disposable oracle. A disposable Rust binary includes all seven exact source files. Its floor
and scalbn calls use the locked libm crate. No Rust library API changes are needed.
The Rust binary writes the table. Two independent generations must match byte for byte.
The sequence is fixed arithmetic in examples/blood_support/reduction.rs. It has no seed.
Each helper has at least 2000 distinct cases. Large reduction tests all four precision modes.
Reduction rows retain the integer and every remainder component as exact bits.
Special inputs use the applicable entry paths. Kernel inputs stay within their source domain.

The check package needs disposable copies of the private math source. tools/blood_stage.py
puts those copies in the staged check package and changes only their namespace.
It adds the expected row count and a digest of the ordered input keys. These assertions
reject missing, repeated, changed or reordered input rows. Results use exact text comparison.
The table and staged source stay in target/. No generated table is a repository fixture.

## Acceptance scenarios

- Private kernels and reduction: gate source checks and native compilation of all seven private helpers.
- Reduction boundaries: math_tests.blood, both native tests.
- Exact reduction replay: gate regeneration, corpus counts and 28517 exact row comparisons.
- Reject a changed bit: check_tests.blood, kernel changed result bit has exact diagnostic;
  the gate also rejects three damaged tables.
- Reduction source attribution: source notices, PROVENANCE.d/blood-reduction.libm.md and NOTICE.
- Reduction verification: the Blood step, focused Cargo tests and individual metadata checks.
- Reduction guardrails: these changes use no board, history, operational database or Petri net.

This project uses native Blood tests for these scenarios. It has no pytest-bdd suite.
No language limit or suspected compiler fault was found for these seven helpers.
