#!/usr/bin/env bash
# Builds the Fortran package with fpm against the C library built in target/release, then runs its tests.
# Needs gfortran and fpm (in $HOME/.local/rlang/bin or on PATH).
set -euo pipefail
export PATH="$HOME/.local/rlang/bin:$PATH"
cd "$(dirname "$0")/.."
ROOT="$PWD"
# fpm puts the link flags before the objects, so the archive is pulled in whole.
LIBS="-Wl,--whole-archive $ROOT/target/release/libricemath_spectral_core_capi.a -Wl,--no-whole-archive -ldl -lpthread -lm"
cd fortran
fpm test --compiler gfortran --flag "-Wall -Wextra -std=f2018 -ffree-line-length-none -fcheck=all" --link-flag "$LIBS" -- "$ROOT/tests/fixtures/values.tsv"
