# Compare the language bindings and the C exports after the C library build.
step "Language functions: removed-function self-test, coverage and C export names"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
language_functions_target="${CARGO_TARGET_DIR:-target}"
python3 -I tools/check_language_functions.py --exports "$language_functions_target/debug/libricemath_agn_capi.so"
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-agn --test language_functions
