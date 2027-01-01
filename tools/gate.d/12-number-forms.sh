# Number forms: the generated f32 and ratio forms are in step with their lists.
step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete

python3 -I tools/gen_capi.py --check
