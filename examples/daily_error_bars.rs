//! Daily work 2: put error bars on a measured spectrum.

use core::error::Error;
use ricemath_spectral_core::{Complex, ComplexVariance, Direction, Norm, fft_scratch_len, fft_u};
use std::io::Write as _;

fn main() -> Result<(), Box<dyn Error>> {
    // 4 voltage samples in V. Each one has a standard uncertainty of 0.1 V.
    let x = [1.0_f64, 2.0, 3.0, 4.0].map(|v| Complex::new(v, 0.0));
    let std_dev = [Complex::new(0.1_f64, 0.0); 4];
    let mut bins = [Complex::ZERO; 4];
    let mut variance = [ComplexVariance {
        re: 0.0,
        im: 0.0,
        covariance: 0.0,
    }; 4];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(4)];
    fft_u(
        &x,
        &std_dev,
        Direction::Forward,
        Norm::Backward,
        &mut bins,
        &mut variance,
        &mut scratch,
    )?;
    let mut out = std::io::stdout().lock();
    for (b, v) in bins.iter().zip(&variance) {
        writeln!(
            out,
            "re {:6.3} +- {:.3} V, im {:6.3} +- {:.3} V",
            b.re,
            v.re.sqrt(),
            b.im,
            v.im.sqrt()
        )?;
    }
    Ok(())
}
