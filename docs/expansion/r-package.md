# R package ricemathagn

Signatures: each function of the Python package that takes numbers (or a line, width kind, band or doublet) and
gives a number or a class has the same name in R: `f([set_key,] args..., std_dev = NULL, settings = NULL)`.
Arguments are vectors (recycled). `std_dev` is a vector for one numeric argument, else a list (by argument name or
by position); the result is then a data frame (value, std_dev, warning, warning_input). A class result is text.
Settings: `settings()`, `settings_from_file()`, `settings_from_env()`, `set_default_settings()`,
`settings_yaml()`, `describe_settings()`, `settings_get()`, `settings_set()`. Errors: `ricemath_agn_error`.

Accuracy: the results have the bits of the C call; `tests/testthat/test-replay.R` compares them with the bits of the
Rust calls (the gate passes `RMR_BITS_FILE`).

Left out (open): the `_budget`, `_propagate` and `_batch` forms, the functions with array or record arguments
(`profile_velocities`, `gaussian_sum_velocities`, the luminosity function estimators), the gradient, and
origin tracking in `describe_settings` (it tells only "default" or "changed"). A set field shows NA as value;
`settings_yaml()` has its name.
