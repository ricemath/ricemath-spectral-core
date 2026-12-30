//! Daily work 1: find the tone in a vibration recording.

use core::error::Error;
use ricemath_spectral_core::{Complex, Norm, fft_scratch_len, rfft, rfftfreq};
use std::io::Write as _;

fn main() -> Result<(), Box<dyn Error>> {
    // 8 acceleration samples in m/s^2, 8000 samples each second (spacing 0.000125 s).
    let x: [f64; 8] = [1.5, 0.5, -0.5, 0.5, 1.5, 0.5, -0.5, 0.5];
    let mut bins = [Complex::ZERO; 5];
    let mut freq = [0.0; 5];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(8)];
    rfft(&x, Norm::Backward, &mut bins, &mut scratch)?;
    rfftfreq(8, 0.000_125, &mut freq)?;
    let mut out = std::io::stdout().lock();
    for (f, b) in freq.iter().zip(&bins) {
        writeln!(out, "{f:5.0} Hz: {:.3} m/s^2", b.re.hypot(b.im) / 8.0)?;
    }
    Ok(())
}
