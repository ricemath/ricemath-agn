//! Exact conversion of the at-most-53-bit integer draws used by the test generators.

pub(super) fn draw_as_f64(value: u64) -> f64 {
    assert!(value <= (1_u64 << 53));
    let high = u32::try_from(value >> 32).unwrap();
    let low = u32::try_from(value & u64::from(u32::MAX)).unwrap();
    f64::from(high) * 4_294_967_296.0 + f64::from(low)
}
