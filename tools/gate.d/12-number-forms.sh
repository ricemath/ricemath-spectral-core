step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi.py --check
python3 -I tools/gen_python_number_forms.py --check
python3 -I tools/gen_wasm_number_forms.py --check
node --test wasm/tests/number_forms.mjs wasm/tests/consumers.mjs
tsc --strict --noEmit --target es2022 --module nodenext wasm/tests/number_forms.mts
