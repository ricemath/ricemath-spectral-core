//! `rfftn` and `irfftn` against `fftn`, round trips, uncertainties and input errors.

use ricemath_spectral_core::{
    Complex, ComplexVariance, Direction, Error, Norm, fftn, fftn_scratch_len, fftn_u, irfftn,
    irfftn_scratch_len, irfftn_u, rfftn, rfftn_scratch_len, rfftn_u,
};

#[cfg(test)]
fn noise(n: usize, seed: u64) -> Vec<f64> {
    let mut s = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
    (0..n)
        .map(|_| {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            f64::from(u32::try_from(s >> 33).unwrap()) / 2_147_483_648.0 - 1.0
        })
        .collect()
}

#[cfg(test)]
fn half(shape: &[usize], last: usize) -> Vec<usize> {
    let mut h = shape.to_vec();
    h[last] = shape[last] / 2 + 1;
    h
}

#[cfg(test)]
fn forward(x: &[f64], shape: &[usize], axes: &[usize], norm: Norm) -> Vec<Complex<f64>> {
    let h: usize = half(shape, *axes.last().unwrap()).iter().product();
    let mut out = vec![Complex::ZERO; h];
    let mut scratch = vec![Complex::ZERO; irfftn_scratch_len(shape, axes)];
    rfftn(x, shape, axes, norm, &mut out, &mut scratch).unwrap();
    out
}

#[test]
fn equals_fftn_on_the_half_spectrum() {
    for (shape, axes) in [
        (vec![3_usize, 4], vec![0_usize, 1]),
        (vec![4, 5], vec![0, 1]),
        (vec![4, 5], vec![1, 0]),
        (vec![2, 3, 6], vec![0, 2]),
        (vec![7], vec![0]),
        (vec![1, 1], vec![0, 1]),
    ] {
        let total: usize = shape.iter().product();
        let x = noise(total, 7);
        let last = *axes.last().unwrap();
        for norm in [Norm::Backward, Norm::Forward, Norm::Ortho] {
            let got = forward(&x, &shape, &axes, norm);
            let c: Vec<_> = x.iter().map(|&v| Complex::new(v, 0.0)).collect();
            let mut full = vec![Complex::ZERO; total];
            let mut scratch = vec![Complex::ZERO; fftn_scratch_len(&shape, &axes)];
            fftn(
                &c,
                &shape,
                &axes,
                Direction::Forward,
                norm,
                &mut full,
                &mut scratch,
            )
            .unwrap();
            let h = half(&shape, last);
            let step: usize = shape[last + 1..].iter().product();
            for (i, g) in got.iter().enumerate() {
                let (outer, kk, inner) = (i / (step * h[last]), i / step % h[last], i % step);
                let w = full[outer * step * shape[last] + kk * step + inner];
                assert!((g.re - w.re).abs() < 1e-12 && (g.im - w.im).abs() < 1e-12);
            }
        }
    }
}

#[test]
fn round_trip_odd_and_even() {
    for (shape, axes) in [
        (vec![3_usize, 5], vec![0_usize, 1]),
        (vec![3, 4], vec![0, 1]),
        (vec![4, 3], vec![1, 0]),
        (vec![6], vec![0]),
        (vec![5], vec![0]),
        (vec![1], vec![0]),
        (vec![2, 3, 4], vec![1, 2]),
    ] {
        let total: usize = shape.iter().product();
        let x = noise(total, 11);
        for norm in [Norm::Backward, Norm::Forward, Norm::Ortho] {
            let bins = forward(&x, &shape, &axes, norm);
            let mut back = vec![0.0; total];
            let mut scratch = vec![Complex::ZERO; irfftn_scratch_len(&shape, &axes)];
            irfftn(&bins, &shape, &axes, norm, &mut back, &mut scratch).unwrap();
            for (a, b) in x.iter().zip(&back) {
                assert!((a - b).abs() < 1e-12, "{shape:?} {axes:?}");
            }
        }
    }
}

#[test]
fn zero_std_dev_gives_plain_bits_and_zero() {
    let (shape, axes) = ([3_usize, 4], [0_usize, 1]);
    let x = noise(12, 3);
    let plain = forward(&x, &shape, &axes, Norm::Backward);
    let (mut out, mut var) = (vec![Complex::ZERO; 9], vec![ComplexVariance::ZERO; 9]);
    let mut scratch = vec![Complex::ZERO; irfftn_scratch_len(&shape, &axes)];
    rfftn_u(
        &x,
        &[0.0],
        &shape,
        &axes,
        Norm::Backward,
        &mut out,
        &mut var,
        &mut scratch,
    )
    .unwrap();
    for (a, b) in out.iter().zip(&plain) {
        assert_eq!(a.re.to_bits(), b.re.to_bits());
        assert_eq!(a.im.to_bits(), b.im.to_bits());
    }
    assert!(
        var.iter()
            .all(|v| v.re == 0.0 && v.im == 0.0 && v.covariance == 0.0)
    );
    let (mut y, mut y0) = (vec![0.0; 12], vec![0.0; 12]);
    irfftn(&plain, &shape, &axes, Norm::Backward, &mut y0, &mut scratch).unwrap();
    let mut u = vec![1.0; 12];
    let zero = [Complex::ZERO];
    irfftn_u(
        &plain,
        &zero,
        &shape,
        &axes,
        Norm::Backward,
        &mut y,
        &mut u,
        &mut scratch,
    )
    .unwrap();
    assert!(y.iter().zip(&y0).all(|(a, b)| a.to_bits() == b.to_bits()));
    assert!(u.iter().all(|&v| v == 0.0));
}

#[test]
fn variance_matches_fftn_u_on_the_half_spectrum() {
    let (shape, axes) = ([3_usize, 4], [0_usize, 1]);
    let x = noise(12, 5);
    let (mut out, mut var) = (vec![Complex::ZERO; 9], vec![ComplexVariance::ZERO; 9]);
    let mut scratch = vec![Complex::ZERO; irfftn_scratch_len(&shape, &axes)];
    rfftn_u(
        &x,
        &[0.3],
        &shape,
        &axes,
        Norm::Ortho,
        &mut out,
        &mut var,
        &mut scratch,
    )
    .unwrap();
    let c: Vec<_> = x.iter().map(|&v| Complex::new(v, 0.0)).collect();
    let (mut fo, mut fv) = (vec![Complex::ZERO; 12], vec![ComplexVariance::ZERO; 12]);
    let way = (Direction::Forward, Norm::Ortho);
    let s = [Complex::new(0.3, 0.0)];
    fftn_u(&c, &s, &shape, &axes, way, &mut fo, &mut fv, &mut scratch).unwrap();
    for i in 0..9 {
        let w = fv[i / 3 * 4 + i % 3];
        assert!((var[i].re - w.re).abs() < 1e-12);
        assert!((var[i].im - w.im).abs() < 1e-12);
        assert!((var[i].covariance - w.covariance).abs() < 1e-12);
    }
}

#[cfg(test)]
fn name_of(e: &Error) -> &'static str {
    match e {
        Error::InvalidInput { name, .. } | Error::Length { name, .. } => name,
        _ => "other",
    }
}

#[test]
fn input_errors() {
    let mut scratch = vec![Complex::ZERO; 64];
    let mut out = vec![Complex::ZERO; 9];
    let x = vec![1.0; 12];
    let run = |x: &[f64],
                   shape: &[usize],
                   axes: &[usize],
                   o: &mut [Complex<f64>],
                   s: &mut [Complex<f64>]| {
        name_of(&rfftn(x, shape, axes, Norm::Backward, o, s).unwrap_err())
    };
    assert_eq!(run(&x, &[3, 4], &[], &mut out, &mut scratch), "axes");
    assert_eq!(run(&x, &[3, 4], &[0, 0], &mut out, &mut scratch), "axes");
    assert_eq!(run(&x, &[3, 4], &[2], &mut out, &mut scratch), "axes");
    assert_eq!(run(&x, &[0, 4], &[1], &mut out, &mut scratch), "shape");
    assert_eq!(run(&x[..11], &[3, 4], &[0, 1], &mut out, &mut scratch), "x");
    assert_eq!(
        run(&x, &[3, 4], &[0, 1], &mut out[..8], &mut scratch),
        "out"
    );
    assert_eq!(
        run(&x, &[3, 4], &[0, 1], &mut out, &mut scratch[..3]),
        "scratch"
    );
    let mut bad = x.clone();
    bad[2] = f64::NAN;
    assert_eq!(run(&bad, &[3, 4], &[0, 1], &mut out, &mut scratch), "x");
    assert!(out.iter().all(|v| v.re == 0.0 && v.im == 0.0));
    let mut y = vec![0.0; 12];
    let (n, a) = (Norm::Backward, [0_usize, 1]);
    let e = irfftn(&out[..8], &[3, 4], &a, n, &mut y, &mut scratch).unwrap_err();
    assert_eq!(name_of(&e), "x");
    let e = irfftn(&out, &[3, 4], &a, n, &mut y[..5], &mut scratch).unwrap_err();
    assert_eq!(name_of(&e), "out");
    let mut var = [ComplexVariance::ZERO; 9];
    let e = rfftn_u(
        &x,
        &[-1.0],
        &[3, 4],
        &a,
        n,
        &mut out,
        &mut var,
        &mut scratch,
    )
    .unwrap_err();
    assert_eq!(name_of(&e), "std_dev");
    let two = [Complex::ZERO; 2];
    let e = irfftn_u(
        &out,
        &two,
        &[3, 4],
        &a,
        n,
        &mut y,
        &mut [0.0; 12],
        &mut scratch,
    )
    .unwrap_err();
    assert_eq!(name_of(&e), "std_dev");
    assert_eq!(
        rfftn_scratch_len(&[3, 4], &a),
        fftn_scratch_len(&[3, 4], &a)
    );
}
