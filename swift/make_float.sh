#!/usr/bin/env bash
# Makes CoreFloat.swift from CoreDouble.swift: the Float functions call the _f32 functions of the C library.
set -euo pipefail
cd "$(dirname "$0")/Sources/RiceMathSpectralCore"
{
  echo "// Made from CoreDouble.swift by swift/make_float.sh. Do not edit by hand."
  sed -e '1,2d' CoreDouble.swift \
    | sed -E -e 's/\bDouble\b/Float/g' -e 's/0\.0\b/0.0 as Float/g' \
      -e 's/rm_spectralcore_c64/rm_spectralcore_c32/g' -e 's/rm_spectralcore_variance64/rm_spectralcore_variance32/g' \
      -e 's/rm_spectralcore_polar64/rm_spectralcore_polar32/g' \
      -e '/_scratch_len\(/! s/\b(rm_spectralcore_[a-z0-9_]+)\(/\1_f32(/g' \
      -e 's/rm_spectralcore_polar32_f32\(/rm_spectralcore_polar32(/g' \
      -e 's/rm_spectralcore_detail_f32\(/rm_spectralcore_detail(/g' \
      -e 's/\bCoreDouble\b/CoreFloat/g'
} > CoreFloat.swift
