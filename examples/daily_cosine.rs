//! Daily work 3: the cosine transform of one row of image pixels.

use core::error::Error;
use ricemath_spectral_core::{Complex, Norm, RealKind, real_scratch_len, real_transform};
use std::io::Write as _;

fn main() -> Result<(), Box<dyn Error>> {
    // 8 grey levels of one image row, from 0 (black) to 255 (white).
    let x = [52.0, 55.0, 61.0, 66.0, 70.0, 61.0, 64.0, 73.0];
    let mut coefficients = [0.0; 8];
    let mut scratch = vec![Complex::ZERO; real_scratch_len(8, RealKind::Dct2)];
    real_transform(
        &x,
        RealKind::Dct2,
        Norm::Ortho,
        &mut coefficients,
        &mut scratch,
    )?;
    let mut out = std::io::stdout().lock();
    for (k, c) in coefficients.iter().enumerate() {
        writeln!(out, "coefficient {k}: {c:8.2} grey levels")?;
    }
    Ok(())
}
