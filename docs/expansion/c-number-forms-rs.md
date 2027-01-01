# C number forms

Generated signatures append `_f32`, `_ratio` or `_i64` to existing C names.
Float calls round the double result once. Rounded ratio and integer calls preserve plain result bits.
The lag ratio result remains exact and checks both signed 64-bit fields.
List and structure conversions requiring additional storage are left out with reasons in docs/c-number-forms.tsv and the C pages.
Other language number forms remain for their own tasks.

Validation: all 303 generated examples pass (0.05 s); rounded outputs match the plain call, and three boundary tests cover exact integers, bad denominators and float/output overflow. Shared-index coverage and existing C reference replays pass.

Package validation: C coverage runs in a checkout. The unpacked Rust crate omits C bindings and tools, so the repository coverage check skips there. Regression tests cover that layout and reject missing inputs in an incomplete checkout.
