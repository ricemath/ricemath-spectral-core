#!/usr/bin/env bash
# Packs the C# package for this platform into target/csharp/pack, then builds and runs the replay
# against that folder only, with no library variable set. Run after: cargo build --release -p capi.
set -euo pipefail
cd "$(dirname "$0")/.."
unset RICEMATH_SPECTRAL_CORE_LIB
case "$(uname -s)" in
  Linux) os=linux; file=libricemath_spectral_core_capi.so ;;
  Darwin) os=osx; file=libricemath_spectral_core_capi.dylib ;;
  *) os=win; file=ricemath_spectral_core_capi.dll ;;
esac
case "$(uname -m)" in
  aarch64 | arm64) arch=arm64 ;;
  *) arch=x64 ;;
esac
rid="$os-$arch"
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
stage=target/csharp/stage
pack=target/csharp/pack
rm -rf "$stage" "$pack" target/csharp/packages
mkdir -p "$stage/runtimes/$rid/native" "$pack"
cp "target/release/$file" "$stage/runtimes/$rid/native/$file"
dotnet pack csharp/src/RiceMath.SpectralCore.csproj -c Release -p:NativeStage="$PWD/$stage" -p:PackageOutputPath="$PWD/$pack"
nupkg="$pack/RiceMath.SpectralCore.$version.nupkg"
[ -f "$nupkg" ] || { echo "ERROR: $nupkg is missing: the package version is not the version of Cargo.toml" >&2; exit 1; }
python3 -I - "$nupkg" "$rid" "$file" <<'PY'
import sys
import zipfile

names = zipfile.ZipFile(sys.argv[1]).namelist()
nuspec = zipfile.ZipFile(sys.argv[1]).read([n for n in names if n.endswith(".nuspec")][0]).decode()
for field in ("<license ", "<readme>", "<repository ", "<projectUrl>", "MIT OR Apache-2.0"):
    assert field in nuspec, "nuspec lacks " + field
assert "<dependency " not in nuspec, "the package has a dependency"
want = "runtimes/%s/native/%s" % (sys.argv[2], sys.argv[3])
assert want in names, want + " is not in the package"
assert "README.md" in names, "README.md is not in the package"
PY
dotnet build csharp/replay/RiceMath.SpectralCore.Replay.csproj -c Release -p:PackageVersion="$version" -p:PackageFolder="$PWD/$pack"
dotnet run --no-build -c Release --project csharp/replay/RiceMath.SpectralCore.Replay.csproj -- tests/fixtures/values.tsv .
