//! The assigned number forms keep the plain result and reject invalid exact inputs.

use ricemath_spectral_core::{
    Complex, Error, ExactNumber, Fraction, Norm, rfft, rfft_ratio, rfftn, rfftn_ratio,
};
use std::process::Command;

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
        let (mut got, mut want) = ([Complex::ZERO; 3], [Complex::ZERO; 3]);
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
fn lists_and_generated_files_pass_the_generator_check() {
    let output = Command::new("python3")
        .args(["-I", "tools/gen_number_forms.py", "--check", "--complete"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("number form check runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn documentation_coverage_excludes_only_generated_names() {
    let output = Command::new("python3")
        .args(["-I", "-c", "import sys; sys.path.insert(0, 'tools'); from check_ada_coverage import rust_names; text = 'pub use module::{plain, plain_ratio, manual_ratio, manual_f32};'; assert rust_names(text, {'plain_ratio'}) == {'plain', 'manual_ratio', 'manual_f32'}; assert rust_names(text) == {'plain', 'plain_ratio', 'manual_ratio', 'manual_f32'}"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output().expect("coverage check runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
