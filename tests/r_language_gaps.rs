//! The R generator must expose the requested C functions in the installed namespace.
use std::path::Path;

#[test]
fn requested_r_bindings_are_exported() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("r").is_dir() {
        eprintln!("r/ is absent from the crate package; skipping repository check");
        return;
    }
    let header = std::fs::read_to_string(root.join("capi/include/ricemath_agn.h")).unwrap();
    let exports = std::fs::read_to_string(root.join("r/NAMESPACE")).unwrap();
    for line in header
        .lines()
        .filter(|line| line.starts_with("int32_t rm_agn_"))
    {
        let name = line
            .strip_prefix("int32_t rm_agn_")
            .unwrap()
            .split('(')
            .next()
            .unwrap();
        if name.ends_with("_budget")
            || name.ends_with("_batch")
            || [
                "binned_density",
                "double_power_law_mag_parameters",
                "gaussian_sum_velocities",
                "one_over_va_density",
                "profile_velocities",
                "settings_set_fraction",
                "settings_validate",
            ]
            .contains(&name)
        {
            assert!(
                exports.contains(&format!("export({name})")),
                "missing R export: {name}"
            );
        }
    }
}
