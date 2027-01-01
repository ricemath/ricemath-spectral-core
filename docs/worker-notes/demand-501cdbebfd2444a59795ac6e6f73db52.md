Read PLAN.md and repository rules first. I inspected the four gate scripts and their modes.
I will add missing-tool checks before dependent commands and add the isolated-path gate step.
The task excludes running the full tools/gate.sh command; I will run the new step directly.
The first step run failed because it used the gate's parent-provided step() function.
I removed that dependency; the exact standalone command now passes and all scripts report the expected missing tool.
Shell syntax, no-SKIPPED search, old-text search, and git diff --check pass; I will finish with the scoped diff review.
