//! Mixed axes and batches against the fixtures, the direct sums and `fft` row by row.

#[cfg(test)]
mod common;

use ricemath_spectral_core::{
    AxisKind, Complex, ComplexVariance, Direction, Error, Float, Norm, RealKind, fft, fft_batch,
    fft_batch_scratch_len, fft_batch_u, fft_scratch_len, fft_u, transform_axes,
    transform_axes_scratch_len, transform_axes_u,
};

#[cfg(test)]
fn noise(n: usize, seed: u64) -> Vec<f64> {
    let mut s = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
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
fn samples(n: usize, seed: u64) -> Vec<Complex<f64>> {
    noise(2 * n, seed)
        .chunks(2)
        .map(|p| Complex::new(p[0], p[1]))
        .collect()
}

#[cfg(test)]
fn kind_of(name: &str) -> AxisKind {
    match name {
        "none" => AxisKind::None,
        "fft" => AxisKind::Fourier(Direction::Forward),
        "dct1" => AxisKind::Real(RealKind::Dct1),
        "dct2" => AxisKind::Real(RealKind::Dct2),
        "dct3" => AxisKind::Real(RealKind::Dct3),
        "dct4" => AxisKind::Real(RealKind::Dct4),
        "dst1" => AxisKind::Real(RealKind::Dst1),
        "dst2" => AxisKind::Real(RealKind::Dst2),
        "dst3" => AxisKind::Real(RealKind::Dst3),
        "dst4" => AxisKind::Real(RealKind::Dst4),
        other => panic!("kind {other}"),
    }
}

#[cfg(test)]
fn all_kinds() -> Vec<AxisKind> {
    [
        "none", "fft", "dct1", "dct2", "dct3", "dct4", "dst1", "dst2", "dst3", "dst4",
    ]
    .map(kind_of)
    .to_vec()
}

#[cfg(test)]
fn run(x: &[Complex<f64>], shape: &[usize], kinds: &[AxisKind], norm: Norm) -> Vec<Complex<f64>> {
    let mut out = vec![Complex::ZERO; x.len()];
    let mut scratch = vec![Complex::ZERO; transform_axes_scratch_len(shape, kinds)];
    transform_axes(x, shape, kinds, norm, &mut out, &mut scratch).unwrap();
    out
}

#[cfg(test)]
fn replay<T: Float>() {
    for r in common::rows("mixed") {
        let shape: Vec<usize> = common::list(r.args[0]);
        let kinds: Vec<AxisKind> = r.args[1].split(',').map(kind_of).collect();
        let v: Vec<f64> = common::list(r.args[2]);
        let x: Vec<Complex<T>> = v
            .chunks(2)
            .map(|p| Complex::new(T::from_f64(p[0]), T::from_f64(p[1])))
            .collect();
        let mut out = vec![Complex::ZERO; x.len()];
        let mut scratch = vec![Complex::ZERO; transform_axes_scratch_len(&shape, &kinds)];
        transform_axes(&x, &shape, &kinds, Norm::Backward, &mut out, &mut scratch).unwrap();
        let expected: Vec<f64> = common::list(r.value);
        let limit = 16.0 * T::EPSILON.to_f64() * r.scale.parse::<f64>().unwrap();
        let got: Vec<T> = out.iter().flat_map(|c| [c.re, c.im]).collect();
        assert_eq!(got.len(), expected.len());
        for (g, e) in got.iter().zip(expected) {
            assert!((g.to_f64() - e).abs() <= limit, "{g} {e} {limit}");
        }
    }
}

#[test]
fn fixture_rows_agree_in_f64_and_f32() {
    replay::<f64>();
    replay::<f32>();
}

#[test]
fn a_cosine_axis_with_no_other_axis_is_the_real_transform_of_each_part() {
    let x = samples(5, 3);
    for kind in all_kinds() {
        let AxisKind::Real(k) = kind else { continue };
        let got = run(&x, &[5], &[kind], Norm::Ortho);
        let re: Vec<f64> = x.iter().map(|c| c.re).collect();
        let mut want = vec![0.0; 5];
        let mut s = vec![Complex::ZERO; ricemath_spectral_core::real_scratch_len(5, k)];
        ricemath_spectral_core::real_transform(&re, k, Norm::Ortho, &mut want, &mut s).unwrap();
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(g.re, *w);
        }
    }
}

#[test]
fn none_axes_only_copy() {
    let x = samples(6, 4);
    assert_eq!(
        run(
            &x,
            &[2, 3],
            &[AxisKind::None, AxisKind::None],
            Norm::Backward
        ),
        x
    );
}

#[cfg(test)]
fn rows_of(lengths: &[usize]) -> Vec<usize> {
    let mut o = vec![0];
    for l in lengths {
        o.push(o.last().unwrap() + l);
    }
    o
}

#[test]
fn each_row_of_a_batch_has_the_bits_of_fft_on_that_row() {
    let sets: [&[usize]; 6] = [
        &[],
        &[0],
        &[5],
        &[3, 0, 8, 1, 0],
        &[16, 7, 9, 12, 2],
        &[1009, 6],
    ];
    for (s, lengths) in sets.iter().enumerate() {
        let offsets = rows_of(lengths);
        let total = *offsets.last().unwrap();
        let x = samples(total, 70 + s as u64);
        let sd = samples(total, 90 + s as u64)
            .iter()
            .map(|c| Complex::new(c.re.abs(), c.im.abs()))
            .collect::<Vec<_>>();
        for way in [Direction::Forward, Direction::Inverse] {
            for norm in [Norm::Backward, Norm::Ortho, Norm::Forward] {
                let mut out = vec![Complex::ZERO; total];
                let mut sc = vec![Complex::ZERO; fft_batch_scratch_len(&offsets)];
                fft_batch(&x, &offsets, way, norm, &mut out, &mut sc).unwrap();
                let mut out_u = vec![Complex::ZERO; total];
                let mut var = vec![ComplexVariance::ZERO; total];
                fft_batch_u(&x, &sd, &offsets, way, norm, &mut out_u, &mut var, &mut sc).unwrap();
                assert_eq!(out, out_u);
                for w in offsets.windows(2) {
                    let (a, b) = (w[0], w[1]);
                    if a == b {
                        continue;
                    }
                    let mut one = vec![Complex::ZERO; b - a];
                    let mut s1 = vec![Complex::ZERO; fft_scratch_len(b - a)];
                    fft(&x[a..b], way, norm, &mut one, &mut s1).unwrap();
                    assert_eq!(&out[a..b], &one[..]);
                    let mut v1 = vec![ComplexVariance::ZERO; b - a];
                    fft_u(&x[a..b], &sd[a..b], way, norm, &mut one, &mut v1, &mut s1).unwrap();
                    assert_eq!(&var[a..b], &v1[..]);
                }
            }
        }
    }
}

#[cfg(test)]
fn named(e: Result<(), Error>) -> &'static str {
    match e {
        Err(Error::InvalidInput { name, .. } | Error::Length { name, .. }) => name,
        other => panic!("{other:?}"),
    }
}

#[test]
fn bad_input_gives_an_error_that_names_the_argument() {
    let x = samples(6, 5);
    let f = [AxisKind::Fourier(Direction::Forward)];
    let two = [AxisKind::None, AxisKind::Fourier(Direction::Forward)];
    let mut out = vec![Complex::ZERO; 6];
    let mut sc = vec![Complex::ZERO; transform_axes_scratch_len(&[2, 3], &two)];
    let mut call =
        |x: &[Complex<f64>], shape: &[usize], kinds: &[AxisKind], sc: &mut [Complex<f64>]| {
            transform_axes(x, shape, kinds, Norm::Backward, &mut out, sc)
        };
    assert_eq!(named(call(&x, &[2, 3], &f, &mut sc)), "kinds");
    assert_eq!(named(call(&x, &[0, 3], &two, &mut sc)), "shape");
    assert_eq!(named(call(&x[..5], &[2, 3], &two, &mut sc)), "x");
    assert_eq!(named(call(&x, &[2, 3], &two, &mut sc[..1])), "scratch");
    let bad = [Complex::new(f64::NAN, 0.0); 6];
    assert_eq!(named(call(&bad, &[2, 3], &two, &mut sc)), "x");
    let dct1 = [AxisKind::None, AxisKind::Real(RealKind::Dct1)];
    assert_eq!(named(call(&x, &[6, 1], &dct1, &mut sc)), "shape");
    let mut one = vec![Complex::ZERO; 5];
    let r = transform_axes(&x, &[2, 3], &two, Norm::Backward, &mut one, &mut sc);
    assert_eq!(named(r), "out");
    // batches
    let mut o = vec![Complex::ZERO; 6];
    let mut s = vec![Complex::ZERO; 8];
    for offsets in [&[][..], &[1, 6], &[0, 5], &[0, 4, 3, 6]] {
        let r = fft_batch(
            &x,
            offsets,
            Direction::Forward,
            Norm::Backward,
            &mut o,
            &mut s,
        );
        assert_eq!(named(r), "offsets");
    }
    let r = fft_batch(
        &x,
        &[0, 6],
        Direction::Forward,
        Norm::Backward,
        &mut o,
        &mut s[..1],
    );
    assert_eq!(named(r), "scratch");
    let r = fft_batch(
        &x,
        &[0, 6],
        Direction::Forward,
        Norm::Backward,
        &mut o[..5],
        &mut s,
    );
    assert_eq!(named(r), "out");
}

#[test]
fn std_dev_errors_name_std_dev() {
    let x = samples(6, 6);
    let kinds = [
        AxisKind::Fourier(Direction::Forward),
        AxisKind::Real(RealKind::Dct2),
    ];
    let mut sc = vec![Complex::ZERO; transform_axes_scratch_len(&[2, 3], &kinds)];
    let (mut out, mut var) = (vec![Complex::ZERO; 6], vec![ComplexVariance::ZERO; 6]);
    let c = Complex::new;
    let cases: [Vec<Complex<f64>>; 5] = [
        vec![c(-1.0, 0.0)],
        vec![c(0.0, f64::NAN)],
        vec![c(f64::INFINITY, 0.0)],
        vec![c(1.0, 1.0); 4],
        vec![],
    ];
    for sd in cases {
        let r = transform_axes_u(
            &x,
            &sd,
            &[2, 3],
            &kinds,
            Norm::Backward,
            &mut out,
            &mut var,
            &mut sc,
        );
        assert_eq!(named(r), "std_dev");
        let r = fft_batch_u(
            &x,
            &sd,
            &[0, 2, 6],
            Direction::Forward,
            Norm::Backward,
            &mut out,
            &mut var,
            &mut sc,
        );
        assert_eq!(named(r), "std_dev");
    }
}

#[test]
fn variances_agree_with_the_direct_sum_and_values_keep_their_bits() {
    let shapes: [&[usize]; 4] = [&[3, 4], &[4, 3], &[2, 3, 4], &[5, 1]];
    let kinds = all_kinds();
    for (i, shape) in shapes.iter().enumerate() {
        let total: usize = shape.iter().product();
        for (m, &k1) in kinds.iter().enumerate() {
            let pick = [
                k1,
                kinds[(m * 3 + i) % kinds.len()],
                kinds[(m + 5) % kinds.len()],
            ];
            let ks = &pick[..shape.len()];
            if shape
                .iter()
                .zip(ks)
                .any(|(&n, k)| n < 2 && *k == AxisKind::Real(RealKind::Dct1))
            {
                continue;
            }
            for norm in [Norm::Backward, Norm::Ortho] {
                let x = samples(total, 11 + m as u64);
                let sd: Vec<Complex<f64>> = samples(total, 55 + m as u64)
                    .iter()
                    .map(|c| Complex::new(c.re.abs(), c.im.abs()))
                    .collect();
                let mut out = vec![Complex::ZERO; total];
                let mut var = vec![ComplexVariance::ZERO; total];
                let mut sc = vec![Complex::ZERO; transform_axes_scratch_len(shape, ks)];
                transform_axes_u(&x, &sd, shape, ks, norm, &mut out, &mut var, &mut sc).unwrap();
                assert_eq!(out, run(&x, shape, ks, norm));
                // The matrix: column j is the transform of the unit vector j.
                let mut want = vec![ComplexVariance::<f64>::ZERO; total];
                for j in 0..total {
                    let mut e = vec![Complex::ZERO; total];
                    e[j] = Complex::new(1.0, 0.0);
                    let col = run(&e, shape, ks, norm);
                    let (p, q) = (sd[j].re.powi(2), sd[j].im.powi(2));
                    for (w, a) in want.iter_mut().zip(&col) {
                        w.re += a.re * a.re * p + a.im * a.im * q;
                        w.im += a.im * a.im * p + a.re * a.re * q;
                        w.covariance += a.re * a.im * (p - q);
                    }
                }
                for (g, w) in var.iter().zip(&want) {
                    let big = w.re.max(w.im).max(1e-300);
                    assert!(
                        (g.re - w.re).abs() <= 1e-12 * big,
                        "{shape:?} {ks:?} {g:?} {w:?}"
                    );
                    assert!(
                        (g.im - w.im).abs() <= 1e-12 * big,
                        "{shape:?} {ks:?} {g:?} {w:?}"
                    );
                    assert!(
                        (g.covariance - w.covariance).abs() <= 1e-12 * big,
                        "{g:?} {w:?}"
                    );
                }
                // A std_dev of zeros gives zero; one value for all samples is accepted.
                let zero = [Complex::ZERO];
                transform_axes_u(&x, &zero, shape, ks, norm, &mut out, &mut var, &mut sc).unwrap();
                assert!(var.iter().all(|v| *v == ComplexVariance::ZERO));
            }
        }
    }
}
