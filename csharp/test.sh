#!/usr/bin/env bash
# Builds the C# assembly with no package source, checks the format, and runs the console tests.
# Needs the .NET SDK 10 and the C library built in target/release. Build output goes under target/csharp.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p target/csharp/no-source
dotnet build csharp/tests/RiceMath.SpectralCore.Tests.csproj -c Release --nologo -v q
dotnet format csharp/tests/RiceMath.SpectralCore.Tests.csproj --verify-no-changes --no-restore
LIB="$PWD/target/release/libricemath_spectral_core_capi.so"
[ -f "$LIB" ] || LIB="$PWD/target/release/libricemath_spectral_core_capi.dylib"
RICEMATH_SPECTRAL_CORE_LIB="$LIB" dotnet run --no-build -c Release --project csharp/tests/RiceMath.SpectralCore.Tests.csproj -- tests/fixtures/values.tsv .
