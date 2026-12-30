//! The guide docs/guide/numbers-with-an-uncertainty.md: each example output is on the page.
use ricemath_spectral_core::{Complex, ComplexVariance, Norm, fft_scratch_len, rfft, rfft_u};

/// The lines that the Rust example of the guide prints.
fn example_lines() -> Result<Vec<String>, ricemath_spectral_core::Error> {
    let x = [1.0_f64, 2.0, 3.0, 4.0];
    let mut plain = [Complex::ZERO; 3];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(4)];
    rfft(&x, Norm::Backward, &mut plain, &mut scratch)?;
    let mut out = [Complex::ZERO; 3];
    let mut variance = [ComplexVariance::ZERO; 3];
    rfft_u(
        &x,
        &[0.5],
        Norm::Backward,
        &mut out,
        &mut variance,
        &mut scratch,
    )?;
    let mut lines = Vec::new();
    for k in 0..3 {
        lines.push(format!("plain bin {k}: {} {}", plain[k].re, plain[k].im));
        lines.push(format!(
            "uncertain bin {k}: {} {} var {} {} {}",
            out[k].re, out[k].im, variance[k].re, variance[k].im, variance[k].covariance
        ));
    }
    Ok(lines)
}

/// The text of the guide, read at run time.
fn page() -> String {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/guide/numbers-with-an-uncertainty.md"
    );
    std::fs::read_to_string(path).unwrap_or_default()
}

#[test]
fn page_has_each_output() -> Result<(), ricemath_spectral_core::Error> {
    if !std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("docs")
        .is_dir()
    {
        // A packaged copy of the crate has no docs folder: only the repository checks the page.
        return Ok(());
    }
    let text = page();
    assert_ne!(text, "");
    for l in example_lines()? {
        assert!(text.contains(&l), "page lacks: {l}");
    }
    Ok(())
}

#[test]
fn zero_std_dev_is_an_exact_number() -> Result<(), ricemath_spectral_core::Error> {
    let x = [1.0_f64, 2.0, 3.0, 4.0];
    let mut out = [Complex::ZERO; 3];
    let mut variance = [ComplexVariance::ZERO; 3];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(4)];
    rfft_u(
        &x,
        &[0.0],
        Norm::Backward,
        &mut out,
        &mut variance,
        &mut scratch,
    )?;
    assert!(
        variance
            .iter()
            .all(|v| v.re == 0.0 && v.im == 0.0 && v.covariance == 0.0)
    );
    Ok(())
}
