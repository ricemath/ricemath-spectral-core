//! The Fourier transforms of any length against the fixtures, the direct sums and the rules.

#[cfg(test)]
mod common;

use ricemath_spectral_core::{
    Complex, ComplexVariance, Direction, Float, Norm, dft_direct, dft_direct_u, fft,
    fft_scratch_len, fft_u, irfft, irfft_u, next_fast_len, rfft, rfft_u,
};

#[cfg(test)]
fn complex<T: Float>(text: &str) -> Vec<Complex<T>> {
    let parts: Vec<f64> = common::list(text);
    let pair = |p: &[f64]| Complex::new(T::from_f64(p[0]), T::from_f64(p[1]));
    parts.chunks(2).map(pair).collect()
}

#[cfg(test)]
fn direction(name: &str) -> Direction {
    if name == "forward" {
        Direction::Forward
    } else {
        Direction::Inverse
    }
}

#[cfg(test)]
fn close<T: Float>(got: &[T], row: &common::Row, factor: f64) {
    let limit = factor * T::EPSILON.to_f64() * row.scale.parse::<f64>().unwrap();
    let expected: Vec<f64> = common::list(row.value);
    assert_eq!(got.len(), expected.len());
    for (g, e) in got.iter().zip(expected) {
        assert!((g.to_f64() - e).abs() <= limit, "{g} {e} {limit}");
    }
}

/// A repeatable list of numbers in [-1, 1) from a linear congruential generator.
#[cfg(test)]
fn noise(n: usize, seed: u64) -> Vec<f64> {
    let mut s = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    let mut next = || {
        s = s
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        f64::from(u32::try_from(s >> 33).unwrap()) / 2_147_483_648.0 - 1.0
    };
    (0..n).map(|_| next()).collect()
}

#[cfg(test)]
fn samples(n: usize, seed: u64) -> Vec<Complex<f64>> {
    let v = noise(2 * n, seed);
    v.chunks(2).map(|p| Complex::new(p[0], p[1])).collect()
}

#[cfg(test)]
fn spread(n: usize, seed: u64) -> Vec<Complex<f64>> {
    samples(n, seed)
        .iter()
        .map(|s| Complex::new(s.re.abs(), s.im.abs()))
        .collect()
}

#[cfg(test)]
fn norm_of(name: &str) -> Norm {
    match name {
        "backward" => Norm::Backward,
        "ortho" => Norm::Ortho,
        _ => Norm::Forward,
    }
}

#[cfg(test)]
fn replay<T: Float>() {
    for r in common::rows("dft") {
        let x = complex::<T>(r.args[2]);
        let mut out = vec![Complex::ZERO; x.len()];
        let mut scratch = vec![Complex::ZERO; fft_scratch_len(x.len())];
        fft(
            &x,
            direction(r.args[0]),
            norm_of(r.args[1]),
            &mut out,
            &mut scratch,
        )
        .unwrap();
        let got: Vec<T> = out.iter().flat_map(|v| [v.re, v.im]).collect();
        close(&got, &r, 16.0);
    }
    for r in common::rows("rfft") {
        let x: Vec<T> = common::list::<f64>(r.args[0])
            .into_iter()
            .map(T::from_f64)
            .collect();
        let mut out = vec![Complex::ZERO; x.len() / 2 + 1];
        let mut scratch = vec![Complex::ZERO; fft_scratch_len(x.len())];
        rfft(&x, Norm::Backward, &mut out, &mut scratch).unwrap();
        let got: Vec<T> = out.iter().flat_map(|v| [v.re, v.im]).collect();
        close(&got, &r, 16.0);
    }
    for r in common::rows("dft_u") {
        let std_dev = complex::<T>(r.args[1]);
        let n = std_dev.len();
        let x = vec![Complex::new(T::ONE, T::ZERO); n];
        let (mut out, mut variance) = (vec![Complex::ZERO; n], vec![ComplexVariance::ZERO; n]);
        let mut scratch = vec![Complex::ZERO; fft_scratch_len(n)];
        let way = direction(r.args[0]);
        fft_u(
            &x,
            &std_dev,
            way,
            Norm::Backward,
            &mut out,
            &mut variance,
            &mut scratch,
        )
        .unwrap();
        let square = |v: &ComplexVariance<T>| [v.re, v.im, v.covariance];
        let mut got: Vec<T> = variance.iter().flat_map(square).collect();
        if way == Direction::Inverse {
            let n = T::from_f64(f64::from(u32::try_from(n).unwrap()));
            for v in &mut got {
                *v = *v * n * n;
            }
        }
        close(&got, &r, 32.0);
        let mut plain = vec![Complex::ZERO; n];
        fft(&x, way, Norm::Backward, &mut plain, &mut scratch).unwrap();
        assert_eq!(out, plain);
    }
}

#[test]
fn the_fast_transforms_replay_the_fixtures() {
    replay::<f64>();
    replay::<f32>();
}

#[test]
fn next_fast_len_replays_the_fixtures() {
    for r in common::rows("next_fast_len") {
        let n: usize = r.args[0].parse().unwrap();
        assert_eq!(next_fast_len(n).unwrap().to_string(), r.value);
    }
    assert!(next_fast_len(0).unwrap_err().to_string().starts_with('n'));
    assert!(next_fast_len(usize::MAX).is_err());
}

#[test]
fn fft_agrees_with_the_direct_sum_for_lengths_1_to_200() {
    for n in 1..=200 {
        let x = samples(n, n as u64);
        let mut scratch = vec![Complex::ZERO; fft_scratch_len(n)];
        for way in [Direction::Forward, Direction::Inverse] {
            let (mut a, mut b) = (vec![Complex::ZERO; n], vec![Complex::ZERO; n]);
            fft(&x, way, Norm::Ortho, &mut a, &mut scratch).unwrap();
            dft_direct(&x, way, Norm::Ortho, &mut b).unwrap();
            for (u, v) in a.iter().zip(&b) {
                assert!(
                    (u.re - v.re).abs() < 1e-12 && (u.im - v.im).abs() < 1e-12,
                    "n={n}"
                );
            }
        }
        let (mut y, mut z) = (vec![Complex::ZERO; n], vec![Complex::ZERO; n]);
        fft(&x, Direction::Forward, Norm::Backward, &mut y, &mut scratch).unwrap();
        fft(&y, Direction::Inverse, Norm::Backward, &mut z, &mut scratch).unwrap();
        for (u, v) in x.iter().zip(&z) {
            assert!(
                (u.re - v.re).abs() < 1e-12 && (u.im - v.im).abs() < 1e-12,
                "n={n}"
            );
        }
    }
}

#[test]
fn large_and_prime_lengths_agree_with_the_direct_sum() {
    for n in [1009, 1000, 1024, 2187, 1031] {
        let x = samples(n, 7);
        let mut scratch = vec![Complex::ZERO; fft_scratch_len(n)];
        let (mut a, mut b) = (vec![Complex::ZERO; n], vec![Complex::ZERO; n]);
        fft(&x, Direction::Forward, Norm::Backward, &mut a, &mut scratch).unwrap();
        dft_direct(&x, Direction::Forward, Norm::Backward, &mut b).unwrap();
        for (u, v) in a.iter().zip(&b) {
            assert!(
                (u.re - v.re).abs() < 1e-10 && (u.im - v.im).abs() < 1e-10,
                "n={n}"
            );
        }
    }
}

#[test]
fn real_transforms_agree_and_round_trip() {
    for n in 1..=100 {
        let real = noise(n, 3 + n as u64);
        let x: Vec<Complex<f64>> = real.iter().map(|&v| Complex::new(v, 0.0)).collect();
        let mut scratch = vec![Complex::ZERO; fft_scratch_len(n)];
        let (mut whole, mut half) = (vec![Complex::ZERO; n], vec![Complex::ZERO; n / 2 + 1]);
        fft(
            &x,
            Direction::Forward,
            Norm::Forward,
            &mut whole,
            &mut scratch,
        )
        .unwrap();
        rfft(&real, Norm::Forward, &mut half, &mut scratch).unwrap();
        for (u, v) in half.iter().zip(&whole) {
            assert!(
                (u.re - v.re).abs() < 1e-12 && (u.im - v.im).abs() < 1e-12,
                "n={n}"
            );
        }
        let mut back = vec![0.0; n];
        irfft(&half, Norm::Forward, &mut back, &mut scratch).unwrap();
        for (u, v) in real.iter().zip(&back) {
            assert!((u - v).abs() < 1e-12, "n={n}");
        }
    }
}

#[test]
fn the_last_bin_of_an_even_irfft_counts_once_and_ignores_its_imaginary_part() {
    let x = [
        Complex::new(1.0, 5.0),
        Complex::new(2.0, 1.0),
        Complex::new(3.0, 9.0),
    ];
    let mut out = [0.0; 4];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(4)];
    irfft(&x, Norm::Forward, &mut out, &mut scratch).unwrap();
    // Bins 1, 2, 3: x[j] = 1 + 2 Re((2 + i) e^(i pi j / 2)) + 3 (-1)^j.
    assert_eq!(out, [8.0, -4.0, 0.0, 0.0]);
}

#[cfg(test)]
fn assert_variances(n: usize) {
    let x = samples(n, 11);
    let std_dev = spread(n, 12);
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(n)];
    for way in [Direction::Forward, Direction::Inverse] {
        let (mut a, mut b) = (vec![Complex::ZERO; n], vec![Complex::ZERO; n]);
        let (mut va, mut vb) = (
            vec![ComplexVariance::ZERO; n],
            vec![ComplexVariance::ZERO; n],
        );
        fft_u(
            &x,
            &std_dev,
            way,
            Norm::Ortho,
            &mut a,
            &mut va,
            &mut scratch,
        )
        .unwrap();
        dft_direct_u(&x, &std_dev, way, Norm::Ortho, &mut b, &mut vb).unwrap();
        let mut plain = vec![Complex::ZERO; n];
        fft(&x, way, Norm::Ortho, &mut plain, &mut scratch).unwrap();
        assert_eq!(a, plain, "same bits, n={n}");
        for (u, v) in va.iter().zip(&vb) {
            assert!((u.re - v.re).abs() < 1e-12, "n={n}");
            assert!((u.im - v.im).abs() < 1e-12, "n={n}");
            assert!((u.covariance - v.covariance).abs() < 1e-12, "n={n}");
        }
    }
}

#[test]
fn fft_u_variances_agree_with_the_direct_sum() {
    for n in (1..=40).chain([97, 128, 150]) {
        assert_variances(n);
    }
}

#[test]
fn rfft_u_agrees_with_the_direct_sum_and_has_the_bits_of_rfft() {
    for n in 1..=40 {
        let real = noise(n, 5);
        let sd: Vec<f64> = noise(n, 6).iter().map(|v| v.abs()).collect();
        let x: Vec<Complex<f64>> = real.iter().map(|&v| Complex::new(v, 0.0)).collect();
        let s: Vec<Complex<f64>> = sd.iter().map(|&v| Complex::new(v, 0.0)).collect();
        let mut scratch = vec![Complex::ZERO; fft_scratch_len(n)];
        let (mut out, mut plain) = (
            vec![Complex::ZERO; n / 2 + 1],
            vec![Complex::ZERO; n / 2 + 1],
        );
        let mut var = vec![ComplexVariance::ZERO; n / 2 + 1];
        rfft_u(&real, &sd, Norm::Backward, &mut out, &mut var, &mut scratch).unwrap();
        rfft(&real, Norm::Backward, &mut plain, &mut scratch).unwrap();
        assert_eq!(out, plain);
        let (mut b, mut vb) = (vec![Complex::ZERO; n], vec![ComplexVariance::ZERO; n]);
        dft_direct_u(&x, &s, Direction::Forward, Norm::Backward, &mut b, &mut vb).unwrap();
        for (u, v) in var.iter().zip(&vb) {
            assert!(
                (u.re - v.re).abs() < 1e-12 && (u.im - v.im).abs() < 1e-12,
                "n={n}"
            );
            assert!((u.covariance - v.covariance).abs() < 1e-12, "n={n}");
        }
        let zero = vec![0.0; n];
        rfft_u(
            &real,
            &zero,
            Norm::Backward,
            &mut out,
            &mut var,
            &mut scratch,
        )
        .unwrap();
        assert!(var.iter().all(|v| *v == ComplexVariance::ZERO));
    }
}

#[test]
fn irfft_u_agrees_with_the_direct_sum_and_has_the_bits_of_irfft() {
    for n in 1..=40 {
        let h = n / 2 + 1;
        let x = samples(h, 21);
        let sd = spread(h, 22);
        let mut scratch = vec![Complex::ZERO; fft_scratch_len(n)];
        let (mut out, mut plain, mut u) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
        irfft_u(&x, &sd, Norm::Backward, &mut out, &mut u, &mut scratch).unwrap();
        irfft(&x, Norm::Backward, &mut plain, &mut scratch).unwrap();
        assert_eq!(out, plain);
        let nf = f64::from(u32::try_from(n).unwrap());
        let c = 1.0 / nf;
        for (j, got) in u.iter().enumerate() {
            let mut var = 0.0;
            for (k, s) in sd.iter().enumerate() {
                let angle =
                    core::f64::consts::TAU * f64::from(u32::try_from((j * k) % n).unwrap()) / nf;
                let single = k == 0 || 2 * k == n;
                let (wa, wb) = if single {
                    (1.0, 0.0)
                } else {
                    (2.0 * angle.cos(), 2.0 * angle.sin())
                };
                var += wa * wa * s.re * s.re + wb * wb * s.im * s.im;
            }
            let want = (var * c * c).sqrt();
            assert!((got - want).abs() < 1e-12, "n={n} j={j} {got} {want}");
        }
        let zero = vec![Complex::ZERO; 1];
        irfft_u(&x, &zero, Norm::Backward, &mut out, &mut u, &mut scratch).unwrap();
        assert!(u.iter().all(|v| *v == 0.0));
    }
}

#[test]
fn errors_name_the_argument_and_nothing_panics() {
    let x = [Complex::new(1.0, 0.0); 7];
    let mut out = [Complex::ZERO; 7];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(7)];
    let (way, norm) = (Direction::Forward, Norm::Backward);
    let name = |e: ricemath_spectral_core::Error| e.to_string();
    assert!(name(fft::<f64>(&[], way, norm, &mut [], &mut scratch).unwrap_err()).starts_with("x:"));
    assert!(name(fft(&x, way, norm, &mut out[..6], &mut scratch).unwrap_err()).starts_with("out:"));
    let short = fft_scratch_len(7) - 1;
    assert!(
        name(fft(&x, way, norm, &mut out, &mut scratch[..short]).unwrap_err())
            .starts_with("scratch:")
    );
    let mut bad = x;
    bad[3].im = f64::NAN;
    assert!(name(fft(&bad, way, norm, &mut out, &mut scratch).unwrap_err()).starts_with("x:"));
    let mut half = [Complex::ZERO; 4];
    assert!(
        name(rfft(&[1.0; 7], norm, &mut half[..3], &mut scratch).unwrap_err()).starts_with("out:")
    );
    assert!(
        name(rfft(&[f64::INFINITY; 7], norm, &mut half, &mut scratch).unwrap_err())
            .starts_with("x:")
    );
    let mut real = [0.0; 7];
    assert!(name(irfft(&half[..3], norm, &mut real, &mut scratch).unwrap_err()).starts_with("x:"));
    assert!(
        name(irfft::<f64>(&half, norm, &mut [], &mut scratch).unwrap_err()).starts_with("out:")
    );
    assert!(
        name(irfft(&half, norm, &mut real, &mut scratch[..3]).unwrap_err()).starts_with("scratch:")
    );
    assert_eq!(out, [Complex::ZERO; 7]);
}

#[test]
fn bad_std_dev_names_std_dev() {
    let x = [Complex::new(1.0, 0.0); 4];
    let (mut out, mut var) = ([Complex::ZERO; 4], [ComplexVariance::ZERO; 4]);
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(4)];
    let (way, norm) = (Direction::Forward, Norm::Backward);
    for s in [-1.0, f64::NAN, f64::INFINITY] {
        for std_dev in [vec![Complex::new(s, 0.0)], vec![Complex::new(0.0, s); 4]] {
            let e = fft_u(&x, &std_dev, way, norm, &mut out, &mut var, &mut scratch).unwrap_err();
            assert!(e.to_string().starts_with("std_dev"));
        }
        let mut half = [Complex::ZERO; 3];
        let mut hv = [ComplexVariance::ZERO; 3];
        let e = rfft_u(&[1.0; 4], &[s], norm, &mut half, &mut hv, &mut scratch).unwrap_err();
        assert!(e.to_string().starts_with("std_dev"));
        let (mut r, mut u) = ([0.0; 4], [0.0; 4]);
        let sd = [Complex::new(s, 0.0)];
        let e = irfft_u(&half, &sd, norm, &mut r, &mut u, &mut scratch).unwrap_err();
        assert!(e.to_string().starts_with("std_dev"));
    }
    let long = [Complex::ZERO; 3];
    let e = fft_u(&x, &long, way, norm, &mut out, &mut var, &mut scratch).unwrap_err();
    assert!(e.to_string().starts_with("std_dev"));
    let e = rfft_u(
        &[1.0; 4],
        &[0.0; 3],
        norm,
        &mut [Complex::ZERO; 3],
        &mut [ComplexVariance::ZERO; 3],
        &mut scratch,
    )
    .unwrap_err();
    assert!(e.to_string().starts_with("std_dev"));
    let e = irfft_u(
        &[Complex::ZERO; 3],
        &[Complex::ZERO; 2],
        norm,
        &mut [0.0; 4],
        &mut [0.0; 4],
        &mut scratch,
    )
    .unwrap_err();
    assert!(e.to_string().starts_with("std_dev"));
}

#[cfg(test)]
fn nonfinite_rfft_keeps_buffers<T: Float>() {
    for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for position in 0..4 {
            let mut x = [T::ONE; 4];
            x[position] = T::from_f64(invalid);
            let sentinel = Complex::new(T::from_f64(37.0), T::from_f64(-19.0));
            let uncertainty = ComplexVariance {
                re: T::from_f64(11.0),
                im: T::from_f64(13.0),
                covariance: T::from_f64(5.0),
            };
            let mut out = [sentinel; 3];
            let mut variance = [uncertainty; 3];
            let mut scratch = vec![Complex::ZERO; fft_scratch_len(4)];
            let error = rfft_u(
                &x,
                &[T::ONE],
                Norm::Backward,
                &mut out,
                &mut variance,
                &mut scratch,
            )
            .unwrap_err();
            assert!(matches!(
                error,
                ricemath_spectral_core::Error::InvalidInput { name: "x", .. }
            ));
            assert_eq!(out, [sentinel; 3]);
            assert_eq!(variance, [uncertainty; 3]);
        }
    }
}

#[test]
fn rfft_u_rejects_nonfinite_before_writing_variance() {
    nonfinite_rfft_keeps_buffers::<f64>();
    nonfinite_rfft_keeps_buffers::<f32>();
}
