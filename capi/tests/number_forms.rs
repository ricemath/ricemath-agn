//! Given exact C inputs, conversion either preserves their value or refuses them.
#![expect(
    clippy::multiple_unsafe_ops_per_block,
    reason = "C boundary assertions share caller storage"
)]
use ricemath_agn_capi::{
    number_forms::rm_ratio, number_forms_generated::*, status::*, types::rm_agn_detail,
};

#[test]
fn rounded_forms_refuse_inexact_integers_and_zero_denominators() {
    let mut output = 7.0;
    let mut detail = rm_agn_detail::new(0);
    // SAFETY: each output points to a live value with the required alignment.
    unsafe {
        assert_eq!(
            rm_agn_virial_product_msun_i64(
                9_007_199_254_740_993,
                1000,
                &raw mut output,
                &raw mut detail
            ),
            RM_AGN_OUT_OF_RANGE
        );
        assert_eq!(output, 7.0);
        assert_eq!(detail.kind, RM_AGN_OUT_OF_RANGE);
        assert_eq!(
            rm_agn_virial_product_msun_ratio(
                rm_ratio {
                    num: 9_007_199_254_740_993,
                    den: 1
                },
                rm_ratio { num: 1000, den: 1 },
                &raw mut output,
                &raw mut detail
            ),
            RM_AGN_OUT_OF_RANGE
        );
        assert_eq!(
            rm_agn_virial_product_msun_ratio(
                rm_ratio { num: 1, den: 0 },
                rm_ratio { num: 1000, den: 1 },
                &raw mut output,
                &raw mut detail
            ),
            RM_AGN_OUT_OF_RANGE
        );
        assert_eq!(output, 7.0);
    }
}

#[test]
fn exact_result_preserves_large_integer_and_checks_output_width() {
    let mut output = rm_ratio { num: 7, den: 1 };
    let mut detail = rm_agn_detail::new(0);
    // SAFETY: each output points to a live value with the required alignment.
    unsafe {
        assert_eq!(
            rm_agn_rest_frame_lag_days_i64(
                9_007_199_254_740_993,
                0,
                &raw mut output,
                &raw mut detail
            ),
            RM_AGN_OK
        );
        assert_eq!(
            output,
            rm_ratio {
                num: 9_007_199_254_740_993,
                den: 1
            }
        );
        assert_eq!(
            rm_agn_rest_frame_lag_days_ratio(
                rm_ratio {
                    num: i64::MAX,
                    den: 1
                },
                rm_ratio { num: -1, den: 2 },
                &raw mut output,
                &raw mut detail
            ),
            RM_AGN_OUT_OF_RANGE
        );
        assert_eq!(
            output,
            rm_ratio {
                num: 9_007_199_254_740_993,
                den: 1
            }
        );
        assert_eq!(
            rm_agn_rest_frame_lag_days_ratio(
                rm_ratio { num: 1, den: 0 },
                rm_ratio { num: 0, den: 1 },
                &raw mut output,
                &raw mut detail
            ),
            RM_AGN_OUT_OF_RANGE
        );
    }
}

#[test]
fn f32_overflow_and_null_output_leave_storage_unchanged() {
    let mut output = 7.0_f32;
    let mut detail = rm_agn_detail::new(0);
    // SAFETY: output and detail are live; null outputs are explicitly supported.
    unsafe {
        assert_eq!(
            rm_agn_eddington_luminosity_erg_s_f32(f32::MAX, &raw mut output, &raw mut detail),
            RM_AGN_NOT_FINITE
        );
        assert_eq!(output, 7.0);
        assert_eq!(
            rm_agn_virial_product_msun_f32(1.0, 1000.0, core::ptr::null_mut(), &raw mut detail),
            RM_AGN_NULL_POINTER
        );
    }
}
