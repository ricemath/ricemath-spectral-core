//! Hand benchmark: `cargo run --release --example bench_fft`.
use ricemath_spectral_core::{Complex, Direction, Norm, fft, fft_scratch_len};
use std::time::Instant;

fn main() {
    for n in [1024usize, 65536] {
        let x: Vec<Complex<f64>> = (0..n).map(|i| Complex::new((i % 13) as f64, 0.5)).collect();
        let mut out = vec![Complex::ZERO; n];
        let mut s = vec![Complex::ZERO; fft_scratch_len(n)];
        let reps = 20_000_000 / n;
        let t = Instant::now();
        for _ in 0..reps {
            fft(&x, Direction::Forward, Norm::Backward, &mut out, &mut s).unwrap();
        }
        println!("{n} {:.1} us", t.elapsed().as_secs_f64() * 1e6 / reps as f64);
    }
}
