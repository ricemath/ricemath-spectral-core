#!/usr/bin/env bash
# Installs the R package against the C library built in target/release, then runs its tests.
# Needs Rscript, R and testthat (in $HOME/.local/rlang/bin or on PATH).
set -euo pipefail
export PATH="$HOME/.local/rlang/bin:$PATH"
cd "$(dirname "$0")/.."
ROOT="$PWD"
export RICEMATH_CAPI_LIB="$ROOT/target/release"
export RICEMATH_CAPI_INC="$ROOT/capi/include"
LIB="$ROOT/target/r-lib"
mkdir -p "$LIB"
R CMD INSTALL --no-docs --preclean --library="$LIB" r
cd r/tests/testthat
R_LIBS="$LIB" Rscript -e 'library(testthat); library(ricemathspectralcore); test_dir(".", reporter = "summary", stop_on_failure = TRUE, package = "ricemathspectralcore")'
