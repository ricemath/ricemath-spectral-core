# Language coverage against the C header, the exports of the C library, and the programs of the C page.
step "Languages: the header and the library, the C page programs"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
cargo build --offline --locked $J --release -p ricemath-spectral-core-capi
python3 -I tools/check_language_functions.py --exports target/release/libricemath_spectral_core_capi.so
if command -v cc >/dev/null 2>&1; then
  python3 -I tools/check_c_page.py target/release/libricemath_spectral_core_capi.a
fi
