//! Hand benchmark, not run by the gate: `cargo test --release --test bench_fft -- --ignored --nocapture`.

use ricemath_spectral_core::{Complex, Direction, Norm, fft, fft_scratch_len};
use std::time::Instant;

#[test]
#[ignore = "hand benchmark; the time depends on the machine"]
fn bench_fft() {
    for n in [1024usize, 65536] {
        let x: Vec<Complex<f64>> = (0..n)
            .map(|i| Complex::new(f64::from(u8::try_from(i % 13).unwrap()), 0.5))
            .collect();
        let mut out = vec![Complex::ZERO; n];
        let mut s = vec![Complex::ZERO; fft_scratch_len(n)];
        let reps = 20_000_000 / n;
        let t = Instant::now();
        for _ in 0..reps {
            fft(&x, Direction::Forward, Norm::Backward, &mut out, &mut s).unwrap();
        }
        println!(
            "{n} {:.1} us",
            t.elapsed().as_secs_f64() * 1e6 / f64::from(u32::try_from(reps).unwrap())
        );
    }
}
