Resolved CHANGELOG.md merge conflict, keeping the COBOL and Java lines.
Gate failure cause: a conda gcc on PATH could not find libcob.h. cobol/test.sh and cobol/tests/check.py now set COB_CC=/usr/bin/gcc when it is unset.
tools/gate.sh ends with GATE GREEN.
