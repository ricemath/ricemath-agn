//! Exact numbers: a fraction of two integers is rounded to `f64` one time only (`spec/exact.md`).

/// The largest size of a numerator or a denominator: 2^53. Each integer up to this size is an
/// exact `f64`.
const LIMIT: u64 = 1 << 53;

/// The `f64` nearest to `num / den`, or `None` when `den` is below 1 or when `num` or `den` is
/// above 2^53 in size. The two conversions are exact and the one division is correctly rounded.
///
/// ```
/// use ricemath_agn::exact::fraction;
/// assert_eq!(fraction(1, 3), Some(1.0 / 3.0));
/// assert_eq!(fraction(1, 0), None);
/// assert_eq!(fraction(i64::MIN, 1), None);
/// ```
///
/// # References
///
/// Method: `docs/methods/exact.md#fraction`.
/// - No published source: definition.
#[must_use]
pub const fn fraction(num: i64, den: i64) -> Option<f64> {
    if den < 1 || den.unsigned_abs() > LIMIT || num.unsigned_abs() > LIMIT {
        return None;
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "numeric code: the form of the formula"
    )]
    Some(num as f64 / den as f64)
}

/// The same value as [`fraction`], for a `const` item. A fraction that `fraction` refuses stops
/// the build.
#[expect(
    clippy::panic,
    reason = "a const item with a refused fraction must stop the build"
)]
pub(crate) const fn ratio(num: i64, den: i64) -> f64 {
    match fraction(num, den) {
        Some(v) => v,
        None => panic!("exact::ratio: the fraction is refused"),
    }
}

#[rustfmt::skip]
#[path = "generated/exact.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::*;

    const THIRD: f64 = ratio(1, 3);

    #[test]
    fn ratio_in_const_equals_fraction() {
        assert_eq!(fraction(1, 3).map(f64::to_bits), Some(THIRD.to_bits()));
    }

    const FOUR_405: f64 = ratio(4, 405);
    const BIG: f64 = ratio(9_007_199_254_740_991, 3);

    #[test]
    fn ratio_gives_the_bits_of_fraction() {
        assert_eq!(fraction(4, 405).map(f64::to_bits), Some(FOUR_405.to_bits()));
        assert_eq!(
            fraction(9_007_199_254_740_991, 3).map(f64::to_bits),
            Some(BIG.to_bits())
        );
    }

    #[test]
    fn limits() {
        assert_eq!(fraction(1 << 53, 1), Some(9_007_199_254_740_992.0));
        assert_eq!(fraction((1 << 53) + 1, 1), None);
        assert_eq!(fraction(1, -1), None);
        assert_eq!(fraction(i64::MIN, 1), None);
        assert_eq!(fraction(1, i64::MAX), None);
    }
}
