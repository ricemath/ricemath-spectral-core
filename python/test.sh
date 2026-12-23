#!/usr/bin/env bash
# Runs the tests of the Python package against the C library built in target/release.
set -euo pipefail
cd "$(dirname "$0")/.."
export PYRMATHSPECTRALCORE_LIB="$PWD/target/release/libricemath_spectral_core_capi.so"
cd python
exec python3 -m unittest discover -s tests -t .
