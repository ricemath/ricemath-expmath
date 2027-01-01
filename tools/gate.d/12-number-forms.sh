step "C number forms: generated declarations, wrappers and index coverage"
python3 -I tools/gen_capi.py --check
python3 -I tools/gen_wasm_forms.py --check
cargo test --offline --locked $J -p ricemath-expmath-capi --test number_forms --test number_forms_f32

step "Python number forms: generated dispatch and hints"
python3 -I tools/gen_python_forms.py --check
