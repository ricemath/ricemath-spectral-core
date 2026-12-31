//! Monte Carlo check of the `_u` forms: a fixed seed, a simulation, and the exact variance.

use ricemath_spectral_core::{
    Complex, ComplexVariance, Direction, Norm, fft, fft_scratch_len, fft_u,
};

/// A small generator with a fixed seed (xorshift64*), so the test gives the same result each run.
#[cfg(test)]
struct Rng(u64);

#[cfg(test)]
impl Rng {
    /// A number in (0, 1).
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let bits = self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11;
        (bits as f64 + 0.5) / (1u64 << 53) as f64
    }

    /// Two independent standard normal numbers (Box-Muller).
    fn normal_pair(&mut self) -> (f64, f64) {
        let radius = (-2.0 * self.unit().ln()).sqrt();
        let angle = core::f64::consts::TAU * self.unit();
        (radius * angle.cos(), radius * angle.sin())
    }
}

#[test]
fn fft_u_variance_matches_a_monte_carlo_simulation() {
    const TRIALS: usize = 40_000;
    let x = [
        Complex::new(1.0, 0.5),
        Complex::new(-2.0, 1.0),
        Complex::new(0.5, -1.5),
        Complex::new(3.0, 2.0),
        Complex::new(-1.0, 0.0),
    ];
    let std_dev = [
        Complex::new(0.3, 0.1),
        Complex::new(0.2, 0.4),
        Complex::new(0.5, 0.2),
        Complex::new(0.1, 0.3),
        Complex::new(0.4, 0.4),
    ];
    let n = x.len();
    let mut out = [Complex::ZERO; 5];
    let mut variance = [ComplexVariance::ZERO; 5];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(n)];
    fft_u(
        &x,
        &std_dev,
        Direction::Forward,
        Norm::Backward,
        &mut out,
        &mut variance,
        &mut scratch,
    )
    .expect("fft_u accepts the input");

    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut sum = [[0.0_f64; 5]; 2];
    let mut square = [[0.0_f64; 5]; 2];
    let mut cross = [0.0_f64; 5];
    let mut noisy = [Complex::ZERO; 5];
    let mut result = [Complex::ZERO; 5];
    for _ in 0..TRIALS {
        for k in 0..n {
            let (a, b) = rng.normal_pair();
            noisy[k] = Complex::new(x[k].re + a * std_dev[k].re, x[k].im + b * std_dev[k].im);
        }
        fft(&noisy, Direction::Forward, Norm::Backward, &mut result, &mut scratch)
            .expect("fft accepts the input");
        for k in 0..n {
            sum[0][k] += result[k].re;
            sum[1][k] += result[k].im;
            square[0][k] += result[k].re * result[k].re;
            square[1][k] += result[k].im * result[k].im;
            cross[k] += result[k].re * result[k].im;
        }
    }
    let count = TRIALS as f64;
    for k in 0..n {
        let mean = (sum[0][k] / count, sum[1][k] / count);
        let var_re = square[0][k] / count - mean.0 * mean.0;
        let var_im = square[1][k] / count - mean.1 * mean.1;
        let cov = cross[k] / count - mean.0 * mean.1;
        let exact = variance[k];
        // The relative error of a sample variance is about sqrt(2 / TRIALS) = 0.7 %; allow 5 %.
        assert!((var_re - exact.re).abs() <= 0.05 * exact.re, "re at {k}: {var_re} vs {}", exact.re);
        assert!((var_im - exact.im).abs() <= 0.05 * exact.im, "im at {k}: {var_im} vs {}", exact.im);
        let scale = (exact.re * exact.im).sqrt();
        assert!(
            (cov - exact.covariance).abs() <= 0.05 * scale,
            "covariance at {k}: {cov} vs {}",
            exact.covariance
        );
        // The mean of the noisy results is the result of the exact input.
        assert!((mean.0 - out[k].re).abs() <= 0.05 * exact.re.sqrt());
        assert!((mean.1 - out[k].im).abs() <= 0.05 * exact.im.sqrt());
    }
}
