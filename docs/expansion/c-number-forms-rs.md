# C number forms

Generated signatures append `_f32`, `_ratio` or `_i64` to existing C names.
Float calls round the double result once. Rounded ratio and integer calls preserve plain result bits.
The lag ratio result remains exact and checks both signed 64-bit fields.
List and structure conversions requiring additional storage are left out with reasons in docs/c-number-forms.tsv and the C pages.
Other language number forms remain for their own tasks.
