# C library 4: calls with uncertainty

New exports in `capi/src/calls_u.rs` (114 functions, one table of `export_u!`, `export_propagate!` and
`export_budget!` lines; the header `capi/include/ricemath_agn.h` is written from the table).

Signatures. The first argument is the settings block (`const void*`), a key of a calibration set or a
demarcation curve (`const char*` and `size_t`), or none. Then come the enum arguments (`int32_t`).
- `rm_agn_<name>_u(first, enums, rm_agn_measured inputs..., rm_agn_uncertain* out_value, rm_agn_detail*)`.
- `rm_agn_<name>_propagate(first, enums, const double* values, const double* std_devs,
  const double* correlation, rm_agn_uncertain* out_value, double* out_gradient, rm_agn_detail*)`.
  `correlation` is the inputs squared numbers, row by row, or null for none. The caller gives one
  `double` for each input in `out_gradient`.
- `rm_agn_<name>_budget(first, enums, rm_agn_measured inputs..., rm_agn_budget* out_value, rm_agn_detail*)`.

A warning is a field of the result (`warning_kind`, `warning_input`). A bad standard deviation gives
`RM_AGN_BAD_STD_DEV` with the input name in `detail.argument`. An output that is not available gives
`RM_AGN_UNAVAILABLE` with the reason in `detail.reason`. After an error the output is unchanged.

Measured. `capi/tests/calls_u.rs` replays the rows of `tests/data/` (fixed inputs for the functions with no
row there) and compares the bits of value, standard deviation, warning, gradient and budget parts with the
Rust call; an exact input gives the value of the plain call. `capi/tests/calls_u_cases.rs` compares the
table with the public functions of the crate, and checks each warning kind, each error status and the
correlation matrix.

Left out (open): `profile_velocities_u`, `gaussian_sum_velocities_u` and `double_power_law_mag_parameters_u`.
They return a struct of results with a standard deviation each; they need a struct and a buffer layout in
the next task. The status `RM_AGN_UNAVAILABLE` is tested only through `failure_of_uncertain`, because only
the two profile functions can give it.
