#!/usr/bin/env bash
# Check the COBOL calls against the repository fixtures and the C library.
set -euo pipefail
cd "$(dirname "$0")/.."
if ! command -v cobc >/dev/null 2>&1; then
  echo "ERROR: cobc (GnuCOBOL 3 or later) is required"
  exit 1
fi
# A conda gcc on PATH cannot see libcob.h; the system gcc can.
if [ -z "${COB_CC:-}" ] && [ -x /usr/bin/gcc ]; then
  export COB_CC=/usr/bin/gcc
fi
version=$(cobc -V | head -n 1)
if [[ ! "$version" =~ GnuCOBOL\)\ ([3-9]|[1-9][0-9]+)\. ]]; then
  echo "ERROR: GnuCOBOL 3 or later is required: $version"
  exit 1
fi
python3 cobol/generate.py --check
python3 cobol/tests/check.py
cobc -x -free -Wall -Werror -fno-gen-c-decl-static-call \
  -A "-include $PWD/cobol/include/rm-calls.h" -I cobol/copy cobol/examples/fft.cob \
  target/release/libricemath_spectral_core_capi.a -ldl -lpthread -lm \
  -o target/cobol/example
output=$(target/cobol/example)
expected=$'10.000 0.000\n-2.000 2.000\n-2.000 0.000\n-2.000 -2.000'
if [ "$output" != "$expected" ]; then
  printf 'COBOL example differs:\n%s\n' "$output"
  exit 1
fi
printf '%s\n' 'COBOL example: PASS'
