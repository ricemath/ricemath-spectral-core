#!/usr/bin/env bash
# The PHP package: lint each file, run the tests and the example of the page with the built C library.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
if ! php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);'; then
  echo "STOP: PHP 8.2 or later is required for the PHP package; this is PHP $(php -r 'echo PHP_VERSION;')" >&2
  exit 1
fi
if ! php -d ffi.enable=1 -r 'exit(extension_loaded("ffi") ? 0 : 1);'; then
  echo "STOP: the PHP extension ffi is not loaded; install or enable ext-ffi" >&2
  exit 1
fi

python3 -I tools/gen_php.py --check
cargo build --release --offline --locked -p ricemath-spectral-core-capi
LIB="$PWD/target/release/libricemath_spectral_core_capi.so"
[ -f "$LIB" ] || LIB="$PWD/target/release/libricemath_spectral_core_capi.dylib"
mkdir -p target/php

# The replay data is tests/fixtures/values.tsv, the file that the Java step replays. No command writes it.
FIXTURES="$PWD/tests/fixtures/values.tsv"

for f in php/src/*.php php/tests/*.php; do
  php -l "$f" >/dev/null
done

run() {
  RICEMATH_SPECTRAL_CORE_LIB="$LIB" php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=stderr "$@"
}
for t in coverage errors loader page; do
  run "php/tests/$t.php"
done
run php/tests/replay.php "$FIXTURES"
echo "PHP package: ok"
