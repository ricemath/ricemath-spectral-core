# Small rules of the repository, the parts list and the pkg-config file of the C library.
step "Basics: files, versions, workflows, links, words, package"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "Parts list and pkg-config file of the C library"
LIB_NAME=ricemath_spectral_core_capi
SBOM_DIR=$(mktemp -d)
cargo build --offline --locked $J --release -p ricemath-spectral-core-capi
python3 -I tools/make_sbom.py ricemath-spectral-core-capi "$SBOM_DIR/capi.cdx.json"
python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["bomFormat"]=="CycloneDX" and d["components"]' "$SBOM_DIR/capi.cdx.json"
if command -v pkg-config >/dev/null 2>&1 && command -v cc >/dev/null 2>&1; then
  mkdir -p "$SBOM_DIR/pkg/include" "$SBOM_DIR/pkg/lib"
  cp capi/include/*.h "$SBOM_DIR/pkg/include/"
  cp target/release/lib${LIB_NAME}.so "$SBOM_DIR/pkg/lib/"
  python3 -I tools/c_pkg_config.py "$SBOM_DIR/pkg" "$LIB_NAME"
  export PKG_CONFIG_PATH="$SBOM_DIR/pkg/lib/pkgconfig"
  # shellcheck disable=SC2046
  cc -std=c99 capi/tests/example.c -o "$SBOM_DIR/example" $(pkg-config --cflags --libs "$LIB_NAME")
  LD_LIBRARY_PATH="$SBOM_DIR/pkg/lib" "$SBOM_DIR/example" >/dev/null
else
  echo "SKIPPED: pkg-config or cc is not installed"
fi
