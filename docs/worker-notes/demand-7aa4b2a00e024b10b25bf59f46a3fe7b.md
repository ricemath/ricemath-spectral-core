# Worker notes demand-7aa4b2a00e024b10b25bf59f46a3fe7b
Plan: add tools/third_party_notices.py (text from packet), run --write to add licence section to NOTICE, fix libm line, add gate step --check, copy NOTICE to go/ and fortran/, wheel LICENSE/NOTICE copies, npm/C checks.
- turn: wrote tools/third_party_notices.py from packet text; next run --write
- turn: gate/pyproject/workflow/npm/gitignore edits applied; next: run notices check + gate
