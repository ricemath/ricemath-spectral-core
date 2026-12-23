//! Transforms along axes, frequency lists and shifts against the fixtures and the direct sums.

#[cfg(test)]
mod common;

use ricemath_spectral_core::{
    Complex, ComplexVariance, Direction, Error, Float, Norm, fftfreq, fftn, fftn_scratch_len,
    fftn_u, fftshift, ifftshift, rfftfreq,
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
fn run(
    x: &[Complex<f64>],
    shape: &[usize],
    axes: &[usize],
    way: Direction,
    norm: Norm,
) -> Vec<Complex<f64>> {
    let mut out = vec![Complex::ZERO; x.len()];
    let mut scratch = vec![Complex::ZERO; fftn_scratch_len(shape, axes)];
    fftn(x, shape, axes, way, norm, &mut out, &mut scratch).unwrap();
    out
}

#[cfg(test)]
fn replay<T: Float>() {
    for r in common::rows("fftn") {
        let shape: Vec<usize> = common::list(r.args[0]);
        let axes: Vec<usize> = common::list(r.args[1]);
        let v: Vec<f64> = common::list(r.args[2]);
        let x: Vec<Complex<T>> = v
            .chunks(2)
            .map(|p| Complex::new(T::from_f64(p[0]), T::from_f64(p[1])))
            .collect();
        let mut out = vec![Complex::ZERO; x.len()];
        let mut scratch = vec![Complex::ZERO; fftn_scratch_len(&shape, &axes)];
        fftn(
            &x,
            &shape,
            &axes,
            Direction::Forward,
            Norm::Backward,
            &mut out,
            &mut scratch,
        )
        .unwrap();
        let expected: Vec<f64> = common::list(r.value);
        let limit = 16.0 * T::EPSILON.to_f64() * r.scale.parse::<f64>().unwrap();
        let got: Vec<T> = out.iter().flat_map(|c| [c.re, c.im]).collect();
        assert_eq!(got.len(), expected.len());
        for (g, e) in got.iter().zip(expected) {
            assert!((g.to_f64() - e).abs() <= limit, "{g} {e} {limit}");
        }
    }
    for name in ["fftfreq", "rfftfreq"] {
        for r in common::rows(name) {
            let n: usize = r.args[0].parse().unwrap();
            let spacing = T::from_f64(r.args[1].parse().unwrap());
            let expected: Vec<f64> = common::list(r.value);
            let mut out = vec![T::ZERO; expected.len()];
            if name == "fftfreq" {
                fftfreq(spacing, &mut out).unwrap();
            } else {
                rfftfreq(n, spacing, &mut out).unwrap();
            }
            let big = expected.iter().fold(1.0_f64, |a, b| a.max(b.abs()));
            let limit = 4.0 * T::EPSILON.to_f64() * big;
            for (g, e) in out.iter().zip(&expected) {
                assert!((g.to_f64() - e).abs() <= limit, "{name} {g:?} {e}");
            }
        }
    }
}

#[test]
fn fixture_rows_agree_in_f64_and_f32() {
    replay::<f64>();
    replay::<f32>();
}

#[test]
fn both_frequency_functions_agree_on_every_row() {
    for r in common::rows("fftfreq") {
        let n: usize = r.args[0].parse().unwrap();
        let spacing: f64 = r.args[1].parse().unwrap();
        let expected: Vec<f64> = common::list(r.value);
        let mut out = vec![0.0; n];
        fftfreq(spacing, &mut out).unwrap();
        assert_eq!(out, expected);
    }
    for r in common::rows("rfftfreq") {
        let n: usize = r.args[0].parse().unwrap();
        let spacing: f64 = r.args[1].parse().unwrap();
        let expected: Vec<f64> = common::list(r.value);
        let mut out = vec![0.0; n / 2 + 1];
        rfftfreq(n, spacing, &mut out).unwrap();
        assert_eq!(out, expected);
    }
}

#[test]
fn one_axis_at_a_time_equals_all_axes_together() {
    let shapes: [&[usize]; 5] = [&[7], &[3, 4], &[5, 1, 6], &[2, 3, 5], &[4, 7, 3]];
    for (i, shape) in shapes.iter().enumerate() {
        let total: usize = shape.iter().product();
        let x = samples(total, 40 + i as u64);
        let all: Vec<usize> = (0..shape.len()).collect();
        for way in [Direction::Forward, Direction::Inverse] {
            let together = run(&x, shape, &all, way, Norm::Ortho);
            let mut step = x.clone();
            for &a in all.iter().rev() {
                step = run(&step, shape, &[a], way, Norm::Ortho);
            }
            for (u, v) in together.iter().zip(&step) {
                assert!((u.re - v.re).abs() < 1e-12 && (u.im - v.im).abs() < 1e-12);
            }
        }
    }
}

#[test]
fn the_round_trip_returns_the_input() {
    let shape = [3, 5, 4];
    let x = samples(60, 9);
    let y = run(&x, &shape, &[2, 0], Direction::Forward, Norm::Backward);
    let z = run(&y, &shape, &[0, 2], Direction::Inverse, Norm::Backward);
    for (u, v) in x.iter().zip(&z) {
        assert!((u.re - v.re).abs() < 1e-12 && (u.im - v.im).abs() < 1e-12);
    }
}

#[test]
fn shifts_agree_with_numpy_and_invert_each_other() {
    let mut x: Vec<i32> = (0..8).collect();
    fftshift(&mut x, &[8], &[0]).unwrap();
    assert_eq!(x, [4, 5, 6, 7, 0, 1, 2, 3]);
    let mut x: Vec<i32> = (0..5).collect();
    fftshift(&mut x, &[5], &[0]).unwrap();
    assert_eq!(x, [3, 4, 0, 1, 2]);
    let mut x: Vec<i32> = (0..6).collect();
    fftshift(&mut x, &[2, 3], &[1]).unwrap();
    assert_eq!(x, [2, 0, 1, 5, 3, 4]);
    for shape in [&[5, 4][..], &[3, 3, 2], &[1, 6]] {
        let total: usize = shape.iter().product();
        let orig: Vec<usize> = (0..total).collect();
        let axes: Vec<usize> = (0..shape.len()).collect();
        let mut x = orig.clone();
        fftshift(&mut x, shape, &axes).unwrap();
        ifftshift(&mut x, shape, &axes).unwrap();
        assert_eq!(x, orig);
    }
}

#[test]
fn rules_and_short_buffers_give_errors_that_name_the_argument() {
    let x = samples(12, 1);
    let mut out = [Complex::ZERO; 12];
    let mut scratch = vec![Complex::ZERO; 64];
    let mut call = |shape: &[usize], axes: &[usize], x: &[Complex<f64>], o: usize, s: usize| {
        let (way, norm) = (Direction::Forward, Norm::Backward);
        fftn(x, shape, axes, way, norm, &mut out[..o], &mut scratch[..s])
            .unwrap_err()
            .to_string()
    };
    assert!(call(&[3, 4], &[0, 0], &x, 12, 64).starts_with("axes"));
    assert!(call(&[3, 4], &[2], &x, 12, 64).starts_with("axes"));
    assert!(call(&[3, 0], &[0], &x, 12, 64).starts_with("shape"));
    assert!(call(&[3, 4], &[0], &x[..11], 12, 64).starts_with('x'));
    assert!(call(&[3, 4], &[0], &x, 11, 64).starts_with("out"));
    assert!(call(&[3, 4], &[0, 1], &x, 12, 3).starts_with("scratch"));
    let mut bad = x.clone();
    bad[3].re = f64::NAN;
    assert!(call(&[3, 4], &[0], &bad, 12, 64).starts_with('x'));
    assert!(matches!(
        fftn(
            &x,
            &[1 << 31, 1 << 31, 1 << 31],
            &[],
            Direction::Forward,
            Norm::Backward,
            &mut [],
            &mut []
        ),
        Err(Error::Overflow { .. })
    ));
    let mut f = [0.0_f64; 4];
    assert!(
        fftfreq(0.0, &mut f)
            .unwrap_err()
            .to_string()
            .starts_with("spacing")
    );
    assert!(fftfreq(f64::NAN, &mut f).is_err());
    assert!(
        fftfreq(1.0, &mut [])
            .unwrap_err()
            .to_string()
            .starts_with("out")
    );
    assert!(
        rfftfreq(4, 1.0, &mut f)
            .unwrap_err()
            .to_string()
            .starts_with("out")
    );
    assert!(
        rfftfreq(0, 1.0, &mut f)
            .unwrap_err()
            .to_string()
            .starts_with('n')
    );
    assert!(fftshift(&mut f, &[3], &[0]).is_err());
    assert!(fftshift(&mut f, &[4], &[1]).is_err());
}

#[test]
fn variances_agree_with_the_direct_sum_and_values_have_the_same_bits() {
    let cases: [(&[usize], &[usize]); 5] = [
        (&[6], &[0]),
        (&[3, 4], &[0, 1]),
        (&[3, 4], &[1]),
        (&[2, 3, 5], &[2, 0]),
        (&[5, 3], &[0, 1]),
    ];
    for (i, (shape, axes)) in cases.iter().enumerate() {
        let n: usize = shape.iter().product();
        let x = samples(n, 70 + i as u64);
        let sd: Vec<Complex<f64>> = samples(n, 90 + i as u64)
            .iter()
            .map(|s| Complex::new(s.re.abs(), s.im.abs()))
            .collect();
        for way in [Direction::Forward, Direction::Inverse] {
            for norm in [Norm::Backward, Norm::Ortho, Norm::Forward] {
                let mut out = vec![Complex::ZERO; n];
                let mut var: Vec<ComplexVariance<f64>> = vec![ComplexVariance::ZERO; n];
                let mut scratch = vec![Complex::ZERO; fftn_scratch_len(shape, axes)];
                fftn_u(
                    &x,
                    &sd,
                    shape,
                    axes,
                    (way, norm),
                    &mut out,
                    &mut var,
                    &mut scratch,
                )
                .unwrap();
                assert_eq!(out, run(&x, shape, axes, way, norm));
                let mut direct: Vec<ComplexVariance<f64>> = vec![ComplexVariance::ZERO; n];
                for j in 0..n {
                    let mut unit = vec![Complex::ZERO; n];
                    unit[j] = Complex::new(1.0, 0.0);
                    let a = run(&unit, shape, axes, way, norm);
                    let (p, q) = (sd[j].re * sd[j].re, sd[j].im * sd[j].im);
                    for (d, c) in direct.iter_mut().zip(&a) {
                        d.re += c.re * c.re * p + c.im * c.im * q;
                        d.im += c.im * c.im * p + c.re * c.re * q;
                        d.covariance += c.re * c.im * (p - q);
                    }
                }
                for (u, v) in var.iter().zip(&direct) {
                    let tol: f64 = 1e-12 * (1.0 + v.re + v.im);
                    assert!(
                        (u.re - v.re).abs() < tol,
                        "{u:?} {v:?} {shape:?} {axes:?} {way:?} {norm:?}"
                    );
                    assert!((u.im - v.im).abs() < tol, "{u:?} {v:?}");
                    assert!((u.covariance - v.covariance).abs() < tol, "{u:?} {v:?}");
                }
            }
        }
    }
}

#[test]
fn zero_std_dev_gives_zero_variance_and_one_value_serves_all() {
    let x = samples(12, 5);
    let mut out = vec![Complex::ZERO; 12];
    let mut var = vec![ComplexVariance::ZERO; 12];
    let mut scratch = vec![Complex::ZERO; fftn_scratch_len(&[3, 4], &[0, 1])];
    let zero = [Complex::ZERO];
    let way = Direction::Forward;
    fftn_u(
        &x,
        &zero,
        &[3, 4],
        &[0, 1],
        (way, Norm::Backward),
        &mut out,
        &mut var,
        &mut scratch,
    )
    .unwrap();
    assert!(var.iter().all(|v| *v == ComplexVariance::ZERO));
    let one = [Complex::new(0.5, 0.25)];
    let all = vec![Complex::new(0.5, 0.25); 12];
    let mut var2 = vec![ComplexVariance::ZERO; 12];
    fftn_u(
        &x,
        &one,
        &[3, 4],
        &[0, 1],
        (way, Norm::Backward),
        &mut out,
        &mut var,
        &mut scratch,
    )
    .unwrap();
    fftn_u(
        &x,
        &all,
        &[3, 4],
        &[0, 1],
        (way, Norm::Backward),
        &mut out,
        &mut var2,
        &mut scratch,
    )
    .unwrap();
    assert_eq!(var, var2);
}

#[test]
fn a_bad_std_dev_gives_an_error_that_names_std_dev() {
    let x = samples(12, 5);
    let mut out = vec![Complex::ZERO; 12];
    let mut var = vec![ComplexVariance::ZERO; 12];
    let mut scratch = vec![Complex::ZERO; fftn_scratch_len(&[3, 4], &[0, 1])];
    let bad_lists = [
        vec![Complex::new(-1.0, 0.0)],
        vec![Complex::new(0.0, f64::NAN)],
        vec![Complex::new(f64::INFINITY, 0.0)],
        vec![Complex::new(1.0, 1.0); 5],
        vec![],
    ];
    for sd in &bad_lists {
        let e = fftn_u(
            &x,
            sd,
            &[3, 4],
            &[0, 1],
            (Direction::Forward, Norm::Backward),
            &mut out,
            &mut var,
            &mut scratch,
        )
        .unwrap_err();
        assert!(e.to_string().starts_with("std_dev"), "{e}");
    }
    let sd = [Complex::new(1.0, 1.0)];
    let e = fftn_u(
        &x,
        &sd,
        &[3, 4],
        &[0, 1],
        (Direction::Forward, Norm::Backward),
        &mut out,
        &mut var[..3],
        &mut scratch,
    )
    .unwrap_err();
    assert!(e.to_string().starts_with("variance"));
}

#[test]
fn transform_axes_rejects_types_v_to_viii() {
    use ricemath_spectral_core::{AxisKind, RealKind, transform_axes, transform_axes_u};
    let kinds = [
        RealKind::Dct5,
        RealKind::Dct6,
        RealKind::Dct7,
        RealKind::Dct8,
        RealKind::Dst5,
        RealKind::Dst6,
        RealKind::Dst7,
        RealKind::Dst8,
    ];
    let x = [Complex::new(1.0, 0.0); 4];
    let sd = [Complex::new(0.0, 0.0)];
    for k in kinds {
        let axis = [AxisKind::Real(k)];
        let mut out = [Complex::ZERO; 4];
        let mut scratch = [Complex::ZERO; 64];
        let r = transform_axes(&x, &[4], &axis, Norm::Backward, &mut out, &mut scratch);
        assert!(matches!(r, Err(Error::InvalidInput { .. })));
        let mut var = [ComplexVariance::default(); 4];
        let r = transform_axes_u(
            &x,
            &sd,
            &[4],
            &axis,
            Norm::Backward,
            &mut out,
            &mut var,
            &mut scratch,
        );
        assert!(matches!(r, Err(Error::InvalidInput { .. })));
    }
}
