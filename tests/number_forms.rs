//! The assigned number forms keep the plain result and reject invalid exact inputs.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ricemath_spectral_core::{
    Complex, Error, ExactNumber, Fraction, Norm, rfft, rfft_ratio, rfftn, rfftn_ratio,
};

#[cfg(test)]
fn bits(values: &[Complex<f64>]) -> Vec<(u64, u64)> {
    values
        .iter()
        .map(|v| (v.re.to_bits(), v.im.to_bits()))
        .collect()
}

#[cfg(test)]
fn compare(exact: &[impl ExactNumber], plain: &[f64]) -> Result<(), Error> {
    let n = plain.len();
    for norm in [Norm::Backward, Norm::Forward, Norm::Ortho] {
        let (mut got, mut want) = (
            vec![Complex::ZERO; n / 2 + 1],
            vec![Complex::ZERO; n / 2 + 1],
        );
        rfft_ratio(
            exact,
            norm,
            &mut got,
            &mut [Complex::ZERO; 64],
            &mut [0.0; 4],
        )?;
        rfft(plain, norm, &mut want, &mut [Complex::ZERO; 64])?;
        assert_eq!(bits(&got), bits(&want));
        rfftn_ratio(
            exact,
            &[n],
            &[0],
            norm,
            &mut got,
            &mut [Complex::ZERO; 64],
            &mut [0.0; 4],
        )?;
        rfftn(plain, &[n], &[0], norm, &mut want, &mut [Complex::ZERO; 64])?;
        assert_eq!(bits(&got), bits(&want));
    }
    Ok(())
}

#[test]
fn each_integer_width_and_exact_ratio_keeps_the_plain_bits() -> Result<(), Error> {
    let plain = [1.0, 2.0, 3.0, 4.0];
    compare(&[1_i32, 2, 3, 4], &plain)?;
    compare(&[1_u32, 2, 3, 4], &plain)?;
    compare(&[1_i64, 2, 3, 4], &plain)?;
    compare(&[1_u64, 2, 3, 4], &plain)?;
    compare(
        &[
            Fraction::from_int(1),
            Fraction::from_int(2),
            Fraction::from_int(3),
            Fraction::from_int(4),
        ],
        &plain,
    )?;
    compare(
        &[(1, 3), (-2, 7), (3, 5), (4, 9)],
        &[1.0 / 3.0, -2.0 / 7.0, 3.0 / 5.0, 4.0 / 9.0],
    )?;
    compare(&[(1, 3), (0, 1), (-2, 7)], &[1.0 / 3.0, 0.0, -2.0 / 7.0])
}

#[test]
fn several_axes_keep_the_plain_bits() -> Result<(), Error> {
    let exact = [(1, 3), (-2, 7), (3, 5), (4, 9)];
    let plain = [1.0 / 3.0, -2.0 / 7.0, 3.0 / 5.0, 4.0 / 9.0];
    for axes in [[0, 1], [1, 0]] {
        let (mut got, mut want) = ([Complex::ZERO; 4], [Complex::ZERO; 4]);
        rfftn_ratio(
            &exact,
            &[2, 2],
            &axes,
            Norm::Ortho,
            &mut got,
            &mut [Complex::ZERO; 64],
            &mut [0.0; 4],
        )?;
        rfftn(
            &plain,
            &[2, 2],
            &axes,
            Norm::Ortho,
            &mut want,
            &mut [Complex::ZERO; 64],
        )?;
        assert_eq!(bits(&got), bits(&want));
    }
    Ok(())
}

#[test]
fn invalid_exact_inputs_leave_the_output_unchanged() {
    for exact in [
        [(1, 0); 4],
        [(1, 1), (2, 1), (9_007_199_254_740_993, 1), (4, 1)],
    ] {
        // Ratios round once, even when their numerator exceeds the exact integer limit.
        let mut got = [Complex::new(7.0, -3.0); 3];
        let result = rfft_ratio(
            &exact,
            Norm::Backward,
            &mut got,
            &mut [Complex::ZERO; 64],
            &mut [0.0; 4],
        );
        if exact[0].1 == 0 {
            assert!(result.is_err());
            assert_eq!(bits(&got), bits(&[Complex::new(7.0, -3.0); 3]));
        } else {
            assert!(result.is_ok());
        }
    }
    for work_len in [0, 3, 4] {
        let mut got = [Complex::new(7.0, -3.0); 3];
        let original = bits(&got);
        assert!(
            rfft_ratio(
                &[u64::MAX; 4],
                Norm::Backward,
                &mut got,
                &mut [Complex::ZERO; 64],
                &mut vec![0.0; work_len]
            )
            .is_err()
        );
        assert_eq!(bits(&got), original);
        assert!(
            rfftn_ratio(
                &[u64::MAX; 4],
                &[4],
                &[0],
                Norm::Backward,
                &mut got,
                &mut [Complex::ZERO; 64],
                &mut vec![0.0; work_len]
            )
            .is_err()
        );
        assert_eq!(bits(&got), original);
    }
}

#[test]
fn exact_numbers_reject_integers_f64_cannot_hold() {
    let limit = 9_007_199_254_740_992_i64; // 2^53
    assert_eq!(limit.to_f64(), Some(9_007_199_254_740_992.0));
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!(u64::MAX.to_f64(), None);
    assert_eq!(i32::MIN.to_f64(), Some(-2_147_483_648.0));
    assert_eq!(7_u32.to_f64(), Some(7.0));
    assert_eq!(
        (1, 3).to_f64(),
        Fraction::new(1, 3).and_then(Fraction::to_float)
    );
    assert_eq!((1, 0).to_f64(), None);
}

#[cfg(test)]
fn run_number_forms_tool(root: &Path, args: &[&str]) -> (bool, String) {
    let path = root.join("tools/gen_number_forms.py");
    let run = Command::new("python3")
        .arg("-I")
        .arg(path)
        .args(args)
        .output()
        .unwrap();
    let text = [run.stdout, run.stderr].concat();
    (run.status.success(), String::from_utf8(text).unwrap())
}

#[test]
fn the_number_forms_check_detects_new_functions_and_open_cells() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !here.join("tools").is_dir() {
        eprintln!("number forms: skipped; the crate package has no tools folder");
        return;
    }
    if !Command::new("python3")
        .arg("--version")
        .output()
        .is_ok_and(|run| run.status.success())
    {
        eprintln!("number forms: skipped; python3 is not available");
        return;
    }
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("number-forms-check");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(root.join("tools")).unwrap();
    let script = "tools/gen_number_forms.py";
    fs::copy(here.join(script), root.join(script)).unwrap();
    let source = root.join("src/a.rs");
    fs::write(
        &source,
        "/// `half(1.0)`\npub fn half(x: f64) -> Result<f64, Error> {}\n\npub fn half_u() {}\n",
    )
    .unwrap();
    assert!(run_number_forms_tool(&root, &["--write", "a"]).0);
    assert_eq!(
        run_number_forms_tool(&root, &["--check"]),
        (
            true,
            "number forms: ok, 1 modules; without a list: none\n".into()
        )
    );
    let text = fs::read_to_string(&source).unwrap();
    fs::write(
        &source,
        format!("{text}\npub fn twice(x: f64) -> f64 {{}}\n"),
    )
    .unwrap();
    let (ok, message) = run_number_forms_tool(&root, &["--check"]);
    assert!(!ok && message.contains("a.tsv: is old"), "{message}");
    assert!(run_number_forms_tool(&root, &["--write", "a"]).0);
    let (ok, message) = run_number_forms_tool(&root, &["--check"]);
    assert!(
        !ok && message.contains("twice: replace the `?`"),
        "{message}"
    );
    let _ = fs::remove_dir_all(&root);
}
