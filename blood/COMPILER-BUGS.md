# Blood compiler faults found while porting ricemath-spectral-core

This file records suspected compiler faults for the Blood developers.
No fault is recorded yet for the modules `error` and `complex`.

## Outline of a fault section

Each suspected fault gets a section with these parts:

- The smallest complete reproducer in a code block.
- The `package.blood` of the reproducer.
- The exact commands.
- The output of `blood --version`.
- The operating system and its version, and the processor architecture.
- The expected output and the actual output, with full messages.
- The workaround.
- Notes on useful experiments.
