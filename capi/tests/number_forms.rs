//! The shared list must have a C binding or a documented reason.

use std::process::Command;

#[test]
fn shared_forms_have_exports_or_a_reason() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let result = Command::new("python3")
        .args(["-I", "tools/gen_capi.py", "--check"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let header = include_str!("../include/ricemath_spectral_core.h");
    let page = include_str!("../../docs/c-api.md")
        .split("## Number types")
        .nth(1)
        .unwrap();
    let list = std::fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    for row in list.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let name = fields[1];
        for (column, suffix) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
            if fields[column] != "-" {
                assert!(
                    header.contains(&format!("rm_spectralcore_{name}_{suffix}(")),
                    "{name}_{suffix}"
                );
            } else if fields[2] != "-" && suffix != "f32" {
                assert!(
                    page.contains(&format!("`{name}`")),
                    "{name}: no page reason"
                );
            }
        }
    }
    for name in ["rfft", "rfftn"] {
        for suffix in ["f32", "ratio", "i64"] {
            assert!(header.contains(&format!("rm_spectralcore_{name}_{suffix}(")));
        }
    }
}

use ricemath_spectral_core::Complex;
use ricemath_spectral_core_capi::{
    Detail, Ratio, STATUS_INVALID_INPUT, STATUS_LENGTH, STATUS_NULL_POINTER, STATUS_OK,
    rm_spectralcore_rfft, rm_spectralcore_rfft_f32, rm_spectralcore_rfft_i64,
    rm_spectralcore_rfft_ratio, rm_spectralcore_rfftn, rm_spectralcore_rfftn_f32,
    rm_spectralcore_rfftn_i64, rm_spectralcore_rfftn_ratio,
};

// Each family needs the same input, output, and error checks at the C boundary.
macro_rules! check_family {
    ($test:ident, $plain:ident, $single:ident, $ratio:ident, $integer:ident,
     $len:expr, [$($extra:expr),*]) => {
        #[test]
        fn $test() {
            let x = [1.0, 2.0, 3.0, 4.0];
            let integers = [1_i64, 2, 3, 4];
            let mut ratios = integers.map(|num| Ratio { num, den: 1 });
            let mut want = [Complex::ZERO; $len];
            let mut got = [Complex::ZERO; $len];
            let mut scratch = [Complex::ZERO; 64];
            let mut work = [0.0; 4];
            let mut detail = Detail { kind: -1, argument: [0; 32], reason: [0; 64] };
            // SAFETY: the arrays are live and disjoint; each pointer has its array length.
            unsafe {
                assert_eq!($plain(x.as_ptr(), 4, $($extra,)* 0, want.as_mut_ptr(), $len,
                    scratch.as_mut_ptr(), 64, &raw mut detail), STATUS_OK);
                assert_eq!($ratio(ratios.as_ptr(), 4, $($extra,)* 0, got.as_mut_ptr(), $len,
                    scratch.as_mut_ptr(), 64, work.as_mut_ptr(), 4, &raw mut detail), STATUS_OK);
                assert_eq!(got, want);
                assert_eq!($integer(integers.as_ptr(), 4, $($extra,)* 0, got.as_mut_ptr(), $len,
                    scratch.as_mut_ptr(), 64, work.as_mut_ptr(), 4, &raw mut detail), STATUS_OK);
                assert_eq!(got, want);
                for input in [
                    [9_007_199_254_740_993, 2, 3, 4],
                    [-9_007_199_254_740_993, 2, 3, 4],
                    [i64::MAX, 2, 3, 4],
                ] {
                    assert_eq!($integer(input.as_ptr(), 4, $($extra,)* 0, got.as_mut_ptr(), $len,
                        scratch.as_mut_ptr(), 64, work.as_mut_ptr(), 4, &raw mut detail),
                        STATUS_INVALID_INPUT);
                    assert_eq!(got, want);
                    assert_eq!(detail.kind, STATUS_INVALID_INPUT);
                    assert_eq!(&detail.argument[..2], b"x\0");
                }
                for value in [Ratio { num: 1, den: 0 },
                    Ratio { num: 9_007_199_254_740_993, den: 1 },
                    Ratio { num: -9_007_199_254_740_993, den: -1 },
                    Ratio { num: 18_014_398_509_481_986, den: 2 }] {
                    ratios[0] = value;
                    assert_eq!($ratio(ratios.as_ptr(), 4, $($extra,)* 0, got.as_mut_ptr(), $len,
                        scratch.as_mut_ptr(), 64, work.as_mut_ptr(), 4, &raw mut detail),
                        STATUS_INVALID_INPUT);
                    assert_eq!(got, want);
                }
                ratios[0] = Ratio { num: 1, den: 1 };
                assert_eq!($ratio(ratios.as_ptr(), 4, $($extra,)* 0, got.as_mut_ptr(), $len,
                    scratch.as_mut_ptr(), 64, work.as_mut_ptr(), 3, &raw mut detail), STATUS_LENGTH);
                assert_eq!(got, want);
                assert_eq!($ratio(core::ptr::null(), 4, $($extra,)* 0, got.as_mut_ptr(), $len,
                    scratch.as_mut_ptr(), 64, work.as_mut_ptr(), 4, &raw mut detail),
                    STATUS_NULL_POINTER);
                assert_eq!(got, want);
                ratios[0] = Ratio { num: 1, den: 3 };
                let fraction = [1.0 / 3.0, 2.0, 3.0, 4.0];
                assert_eq!($plain(fraction.as_ptr(), 4, $($extra,)* 0, want.as_mut_ptr(), $len,
                    scratch.as_mut_ptr(), 64, core::ptr::null_mut()), STATUS_OK);
                assert_eq!($ratio(ratios.as_ptr(), 4, $($extra,)* 0, got.as_mut_ptr(), $len,
                    scratch.as_mut_ptr(), 64, work.as_mut_ptr(), 4, core::ptr::null_mut()), STATUS_OK);
                assert_eq!(got, want);
            }
            let x32 = [1.0_f32, 2.0, 3.0, 4.0];
            let mut out32 = [Complex::ZERO; $len];
            let mut sc32 = [Complex::ZERO; 64];
            // SAFETY: the arrays are live and disjoint; each pointer has its array length.
            unsafe {
                assert_eq!($single(x32.as_ptr(), 4, $($extra,)* 0, out32.as_mut_ptr(), $len,
                    sc32.as_mut_ptr(), 64, core::ptr::null_mut()), STATUS_OK);
            }
            // The example has integral values. Compare with the plain result again.
            // SAFETY: the arrays are live and disjoint; each pointer has its array length.
            unsafe {
                assert_eq!($plain(x.as_ptr(), 4, $($extra,)* 0, want.as_mut_ptr(), $len,
                    scratch.as_mut_ptr(), 64, core::ptr::null_mut()), STATUS_OK);
            }
            for (a, b) in out32.iter().zip(want) {
                assert!((f64::from(a.re) - b.re).abs() < 1.0e-5);
                assert!((f64::from(a.im) - b.im).abs() < 1.0e-5);
            }
            // A value above the single range is nonfinite at the float boundary.
            let large = [f32::INFINITY; 4];
            let before = out32;
            // SAFETY: the arrays are live and disjoint; each pointer has its array length.
            unsafe {
                assert_eq!($single(large.as_ptr(), 4, $($extra,)* 0, out32.as_mut_ptr(), $len,
                    sc32.as_mut_ptr(), 64, core::ptr::null_mut()), STATUS_INVALID_INPUT);
            }
            assert_eq!(out32, before);
        }
    };
}

check_family!(
    rfft_number_inputs,
    rm_spectralcore_rfft,
    rm_spectralcore_rfft_f32,
    rm_spectralcore_rfft_ratio,
    rm_spectralcore_rfft_i64,
    3,
    []
);
check_family!(
    rfftn_number_inputs,
    rm_spectralcore_rfftn,
    rm_spectralcore_rfftn_f32,
    rm_spectralcore_rfftn_ratio,
    rm_spectralcore_rfftn_i64,
    4,
    [[2_usize, 2].as_ptr(), 2, [0_usize, 1].as_ptr(), 2]
);

#[cfg(test)]
#[path = "generated/native_forms.rs"]
mod native_forms;
