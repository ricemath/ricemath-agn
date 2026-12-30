//! Each case of spec/config_cases.tsv through the C calls gives the same result as in Rust.
#![expect(
    clippy::panic,
    clippy::undocumented_unsafe_blocks,
    clippy::multiple_unsafe_ops_per_block,
    trivial_numeric_casts,
    reason = "test code: a failed unwrap, index or panic is a failed test"
)]
#![expect(
    unsafe_code,
    clippy::borrow_as_ptr,
    clippy::cast_sign_loss,
    clippy::doc_markdown,
    clippy::many_single_char_names,
    clippy::semicolon_if_nothing_returned,
    reason = "numeric code: the form of the formula"
)]

use core::ffi::{c_char, c_void};
use core::ptr;
use std::fs;

use ricemath_agn::Settings;
use ricemath_agn_capi::settings::*;
use ricemath_agn_capi::status::*;
use ricemath_agn_capi::types::{rm_agn_detail, rm_agn_measured, rm_agn_setting_info};

fn unescape(s: &str) -> String {
    s.replace("\\n", "\n")
        .replace("\\r", "\r")
        .replace("\\t", "\t")
}

fn code_of(name: &str) -> i32 {
    match name {
        "UnknownKey" => RM_AGN_CONFIG_UNKNOWN_KEY,
        "UnknownSet" => RM_AGN_CONFIG_UNKNOWN_SET,
        "BadNumber" => RM_AGN_CONFIG_BAD_NUMBER,
        "OutOfRange" => RM_AGN_CONFIG_OUT_OF_RANGE,
        "NegativeStdDev" => RM_AGN_CONFIG_NEGATIVE_STD_DEV,
        "BadSyntax" => RM_AGN_CONFIG_BAD_SYNTAX,
        "TooDeep" => RM_AGN_CONFIG_TOO_DEEP,
        "DuplicateKey" => RM_AGN_CONFIG_DUPLICATE_KEY,
        "DuplicateSection" => RM_AGN_CONFIG_DUPLICATE_SECTION,
        "NotSupported" => RM_AGN_CONFIG_NOT_SUPPORTED,
        other => panic!("unknown kind {other}"),
    }
}

fn p(s: &str) -> *const c_char {
    s.as_ptr().cast()
}

fn block() -> Box<Settings> {
    // The block is made by the C call, as a C caller does it, in memory of the right size.
    let mut size = 0usize;
    let mut align = 0usize;
    unsafe {
        assert_eq!(rm_agn_settings_size(&mut size, ptr::null_mut()), RM_AGN_OK);
        assert_eq!(
            rm_agn_settings_align(&mut align, ptr::null_mut()),
            RM_AGN_OK
        );
    }
    assert_eq!(
        (size, align),
        (size_of::<Settings>(), align_of::<Settings>())
    );
    let mut b = Box::new(Settings::DEFAULT);
    let at = ptr::from_mut(&mut *b).cast::<c_void>();
    unsafe { assert_eq!(rm_agn_settings_default(at, ptr::null_mut()), RM_AGN_OK) };
    b
}

#[test]
fn each_config_case_gives_the_same_result_through_c() {
    let text = fs::read_to_string(format!(
        "{}/../spec/config_cases.tsv",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let mut n = 0;
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let f: Vec<&str> = line.split('\t').collect();
        let (id, form, input, expect) = (f[0], f[1], unescape(f[2]), f[3]);
        let checks = f.get(4).copied().unwrap_or("");
        // The Rust result.
        let mut rust = Settings::DEFAULT;
        let rust_result = if form == "yaml" {
            rust.apply_yaml(&input)
        } else {
            rust.apply_env_text(&input)
        };
        // The C result.
        let mut b = block();
        let at = ptr::from_mut(&mut *b).cast::<c_void>();
        let mut applied = usize::MAX;
        let mut detail = rm_agn_detail::new(-1);
        let status = unsafe {
            if form == "yaml" {
                rm_agn_settings_apply_yaml(at, p(&input), input.len(), &mut applied, &mut detail)
            } else {
                rm_agn_settings_apply_env_text(
                    at,
                    p(&input),
                    input.len(),
                    &mut applied,
                    &mut detail,
                )
            }
        };
        let words: Vec<&str> = expect.split(' ').collect();
        if words[0] == "ok" {
            assert_eq!(status, RM_AGN_OK, "case {id}");
            assert_eq!(applied, words[1].parse::<usize>().unwrap(), "case {id}");
            assert_eq!(rust_result, Ok(applied), "case {id}");
        } else {
            assert_eq!(status, code_of(words[1]), "case {id}");
            assert_eq!(detail.kind, status, "case {id}");
            assert_eq!(detail.line, words[2].parse::<u32>().unwrap(), "case {id}");
            assert_eq!(applied, usize::MAX, "case {id}: output unchanged");
            let e = rust_result.unwrap_err();
            assert_eq!(
                (detail.line, detail.start, detail.end),
                (e.line, e.start, e.end),
                "case {id}"
            );
        }
        assert_eq!(*b, rust, "case {id}: same settings as Rust");
        for check in checks.split(';').filter(|c| !c.is_empty()) {
            let (key, vals) = check.split_once('=').unwrap();
            let (v, sd) = vals.split_once(' ').unwrap();
            let mut m = rm_agn_measured {
                value: -1.0,
                std_dev: -1.0,
            };
            let st = unsafe { rm_agn_settings_get(at, p(key), key.len(), &mut m, ptr::null_mut()) };
            assert_eq!(st, RM_AGN_OK, "case {id} {key}");
            assert_eq!(
                (m.value, m.std_dev),
                (v.parse().unwrap(), sd.parse().unwrap()),
                "case {id} {key}"
            );
        }
        n += 1;
    }
    assert_eq!(n, 41);
}

#[test]
fn each_null_pointer_gives_its_status() {
    let mut b = block();
    let at = ptr::from_mut(&mut *b).cast::<c_void>();
    let key = "constants.speed_of_light";
    let mut m = rm_agn_measured {
        value: 0.0,
        std_dev: 0.0,
    };
    let mut n = 0usize;
    let mut flag = 0i32;
    let mut fp = 0u64;
    let mut info: rm_agn_setting_info = unsafe { core::mem::zeroed() };
    let null = ptr::null_mut::<rm_agn_detail>();
    let mut d = rm_agn_detail::new(-1);
    unsafe {
        let all = [
            rm_agn_settings_size(ptr::null_mut(), null),
            rm_agn_settings_align(ptr::null_mut(), null),
            rm_agn_settings_default(ptr::null_mut(), &mut d),
            rm_agn_settings_get(ptr::null(), p(key), key.len(), &mut m, null),
            rm_agn_settings_get(at, ptr::null(), 0, &mut m, null),
            rm_agn_settings_get(at, p(key), key.len(), ptr::null_mut(), null),
            rm_agn_settings_set(ptr::null_mut(), p(key), key.len(), 1.0, 0.0, null),
            rm_agn_settings_set(at, ptr::null(), 0, 1.0, 0.0, null),
            rm_agn_settings_set_fraction(ptr::null_mut(), p(key), key.len(), 1, 2, null),
            rm_agn_settings_set_fraction(at, ptr::null(), 0, 1, 2, null),
            rm_agn_settings_set_named(ptr::null_mut(), p(key), key.len(), p("x"), 1, null),
            rm_agn_settings_set_named(at, ptr::null(), 0, p("x"), 1, null),
            rm_agn_settings_set_named(at, p(key), key.len(), ptr::null(), 0, null),
            rm_agn_settings_apply_yaml(ptr::null_mut(), p("a"), 1, &mut n, null),
            rm_agn_settings_apply_yaml(at, ptr::null(), 0, &mut n, null),
            rm_agn_settings_apply_yaml(at, p("a"), 1, ptr::null_mut(), null),
            rm_agn_settings_apply_env_text(ptr::null_mut(), p("a"), 1, &mut n, null),
            rm_agn_settings_apply_env_text(at, ptr::null(), 0, &mut n, null),
            rm_agn_settings_apply_env_text(at, p("a"), 1, ptr::null_mut(), null),
            rm_agn_settings_apply_env_var(ptr::null_mut(), p("a"), 1, p("b"), 1, &mut flag, null),
            rm_agn_settings_apply_env_var(at, ptr::null(), 0, p("b"), 1, &mut flag, null),
            rm_agn_settings_apply_env_var(at, p("a"), 1, ptr::null(), 0, &mut flag, null),
            rm_agn_settings_apply_env_var(at, p("a"), 1, p("b"), 1, ptr::null_mut(), null),
            rm_agn_settings_yaml(ptr::null(), ptr::null_mut(), 0, &mut n, null),
            rm_agn_settings_yaml(at, ptr::null_mut(), 0, &mut n, null),
            rm_agn_settings_yaml(at, p("a").cast_mut(), 1, ptr::null_mut(), null),
            rm_agn_settings_fingerprint(ptr::null(), &mut fp, null),
            rm_agn_settings_fingerprint(at, ptr::null_mut(), null),
            rm_agn_settings_validate(ptr::null(), null),
            rm_agn_settings_info_count(ptr::null_mut(), null),
            rm_agn_settings_info(0, ptr::null_mut(), null),
        ];
        for (i, s) in all.iter().enumerate() {
            assert_eq!(*s, RM_AGN_NULL_POINTER, "call {i}");
        }
    }
    assert_eq!(d.kind, RM_AGN_NULL_POINTER);
    assert_eq!((m.value, n, flag, fp), (0.0, 0, 0, 0), "outputs unchanged");
    assert_eq!(*b, Settings::DEFAULT);
    let _ = &mut info;
}

#[test]
fn text_that_is_not_utf8_and_a_short_buffer_give_their_status() {
    let mut b = block();
    let at = ptr::from_mut(&mut *b).cast::<c_void>();
    let bad = [0xffu8, 0xfe];
    let mut n = 0usize;
    let mut d = rm_agn_detail::new(-1);
    let mut buf = [0 as c_char; 4];
    unsafe {
        assert_eq!(
            rm_agn_settings_apply_yaml(at, bad.as_ptr().cast(), 2, &mut n, &mut d),
            RM_AGN_BAD_UTF8
        );
        assert_eq!(d.kind, RM_AGN_BAD_UTF8);
        assert_eq!(
            rm_agn_settings_yaml(at, buf.as_mut_ptr(), buf.len(), &mut n, &mut d),
            RM_AGN_BUFFER_TOO_SMALL
        );
    }
    assert_eq!(n, Settings::DEFAULT.yaml().to_string().len() + 1);
}

#[test]
fn yaml_and_fingerprint_match_rust() {
    let mut b = block();
    let at = ptr::from_mut(&mut *b).cast::<c_void>();
    let want = Settings::DEFAULT.yaml().to_string();
    let mut buf = vec![0 as c_char; want.len() + 1];
    let mut needed = 0usize;
    let mut fp = 0u64;
    unsafe {
        assert_eq!(
            rm_agn_settings_yaml(
                at,
                buf.as_mut_ptr(),
                buf.len(),
                &mut needed,
                ptr::null_mut()
            ),
            RM_AGN_OK
        );
        assert_eq!(
            rm_agn_settings_fingerprint(at, &mut fp, ptr::null_mut()),
            RM_AGN_OK
        );
    }
    assert_eq!(needed, want.len() + 1);
    let got: Vec<u8> = buf[..want.len()].iter().map(|c| *c as u8).collect();
    assert_eq!(got, want.as_bytes());
    assert_eq!(buf[want.len()], 0);
    assert_eq!(fp, Settings::DEFAULT.fingerprint());
}

#[test]
fn info_matches_rust() {
    let mut count = 0usize;
    unsafe {
        assert_eq!(
            rm_agn_settings_info_count(&mut count, ptr::null_mut()),
            RM_AGN_OK
        )
    };
    assert_eq!(count, Settings::info().len());
    for (i, want) in Settings::info().iter().enumerate() {
        let mut info: rm_agn_setting_info = unsafe { core::mem::zeroed() };
        unsafe {
            assert_eq!(
                rm_agn_settings_info(i, &mut info, ptr::null_mut()),
                RM_AGN_OK
            )
        };
        let key = unsafe { core::slice::from_raw_parts(info.key.cast::<u8>(), info.key_len) };
        let text = unsafe { core::slice::from_raw_parts(info.text.cast::<u8>(), info.text_len) };
        assert_eq!((key, text), (want.key.as_bytes(), want.text.as_bytes()));
        assert_eq!(info.exact, i32::from(want.exact));
    }
}

#[test]
fn error_kinds_map_to_codes() {
    use ricemath_agn::{Error, UncertainError};
    assert_eq!(
        failure_of_error(&Error::OutOfRange { argument: "x" }).status,
        RM_AGN_OUT_OF_RANGE
    );
    assert_eq!(
        failure_of_error(&Error::NotFinite { argument: "x" }).status,
        RM_AGN_NOT_FINITE
    );
    let e = UncertainError::BadStdDev { input: "mass" };
    let f = failure_of_uncertain(&e);
    assert_eq!((f.status, f.detail.argument_len), (RM_AGN_BAD_STD_DEV, 4));
    assert_eq!(
        failure_of_uncertain(&UncertainError::BadCorrelation { reason: "r" }).status,
        RM_AGN_BAD_CORRELATION
    );
    assert_eq!(
        failure_of_uncertain(&UncertainError::Plain(Error::NotFinite { argument: "a" })).status,
        RM_AGN_NOT_FINITE
    );
}
