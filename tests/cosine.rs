//! Cosine and sine transforms: fixtures, inverse rules and independent errors.

#[cfg(test)]
mod common;

use ricemath_spectral_core::{
    Complex, Float, Norm, RealKind, inverse_real_transform, real_scratch_len, real_transform,
    real_transform_u,
};

const KINDS: [RealKind; 8] = [
    RealKind::Dct1,
    RealKind::Dct2,
    RealKind::Dct3,
    RealKind::Dct4,
    RealKind::Dst1,
    RealKind::Dst2,
    RealKind::Dst3,
    RealKind::Dst4,
];
const NORMS: [Norm; 3] = [Norm::Backward, Norm::Forward, Norm::Ortho];

#[cfg(test)]
fn replay<T: Float>() {
    for row in common::rows("real_transform") {
        let kind = KINDS[[
            "dct1", "dct2", "dct3", "dct4", "dst1", "dst2", "dst3", "dst4",
        ]
        .iter()
        .position(|s| *s == row.args[0])
        .unwrap()];
        let x: Vec<T> = common::list::<f64>(row.args[1])
            .into_iter()
            .map(T::from_f64)
            .collect();
        let mut out = vec![T::ZERO; x.len()];
        let mut scratch = vec![Complex::ZERO; real_scratch_len(x.len(), kind)];
        real_transform(&x, kind, Norm::Backward, &mut out, &mut scratch).unwrap();
        let limit = 48.0 * T::EPSILON.to_f64() * row.scale.parse::<f64>().unwrap();
        for (got, want) in out.iter().zip(common::list::<f64>(row.value)) {
            assert!(
                (got.to_f64() - want).abs() <= limit,
                "{kind:?}: {got} != {want}"
            );
        }
    }
}

#[test]
fn fixtures_f64_and_f32() {
    replay::<f64>();
    replay::<f32>();
}

#[cfg(test)]
fn properties<T: Float>() {
    for n in [1, 2, 5, 6, 11, 17, 31, 64, 101] {
        let x: Vec<T> = (0..n)
            .map(|j| T::from_f64((f64::from(u32::try_from(j).unwrap()) * 1.7).sin()))
            .collect();
        for kind in KINDS {
            if n == 1 && kind == RealKind::Dct1 {
                continue;
            }
            let mut scratch = vec![Complex::ZERO; real_scratch_len(n, kind)];
            for norm in NORMS {
                let mut out = vec![T::ZERO; n];
                let mut back = vec![T::ZERO; n];
                real_transform(&x, kind, norm, &mut out, &mut scratch).unwrap();
                inverse_real_transform(&out, kind, norm, &mut back, &mut scratch).unwrap();
                let tolerance = 256.0 * T::EPSILON.to_f64();
                for (a, b) in x.iter().zip(back) {
                    assert!(
                        (a.to_f64() - b.to_f64()).abs() < tolerance,
                        "{kind:?} {norm:?} {n}"
                    );
                }
                if norm == Norm::Ortho {
                    let energy = |v: &[T]| v.iter().map(|a| a.to_f64().powi(2)).sum::<f64>();
                    assert!(
                        (energy(&x) - energy(&out)).abs()
                            < tolerance * f64::from(u32::try_from(n).unwrap())
                    );
                }
            }
        }
    }
}

#[test]
fn inverse_and_ortho_energy() {
    properties::<f64>();
    properties::<f32>();
}

/// Independent defining matrix, with the endpoint factors applied explicitly.
#[cfg(test)]
fn coefficient(n: usize, j: usize, k: usize, kind: RealKind, norm: Norm) -> f64 {
    let (first_j, last_j, first_k, last_k) = (j == 0, j == n - 1, k == 0, k == n - 1);
    let (n, j, k) = (
        f64::from(u32::try_from(n).unwrap()),
        f64::from(u32::try_from(j).unwrap()),
        f64::from(u32::try_from(k).unwrap()),
    );
    let (a, b, d, sine) = match kind {
        RealKind::Dct1 => (j, k, n - 1.0, false),
        RealKind::Dct2 => (j + 0.5, k, n, false),
        RealKind::Dct3 => (j, k + 0.5, n, false),
        RealKind::Dct4 => (j + 0.5, k + 0.5, n, false),
        RealKind::Dst1 => (j + 1.0, k + 1.0, n + 1.0, true),
        RealKind::Dst2 => (j + 0.5, k + 1.0, n, true),
        RealKind::Dst3 => (j + 1.0, k + 0.5, n, true),
        RealKind::Dst4 => (j + 0.5, k + 0.5, n, true),
        _ => (j, k, n, false), // types V to VIII are checked in tests/trig.rs
    };
    let angle = core::f64::consts::PI * a * b / d;
    let mut c = 2.0 * if sine { angle.sin() } else { angle.cos() };
    let input_end = match kind {
        RealKind::Dct1 => first_j || last_j,
        RealKind::Dct3 => first_j,
        RealKind::Dst3 => last_j,
        _ => false,
    };
    if input_end {
        c *= if norm == Norm::Ortho {
            0.5_f64.sqrt()
        } else {
            0.5
        };
    }
    if norm == Norm::Ortho {
        let output_end = match kind {
            RealKind::Dct1 => first_k || last_k,
            RealKind::Dct2 => first_k,
            RealKind::Dst2 => last_k,
            _ => false,
        };
        if output_end {
            c /= 2.0_f64.sqrt();
        }
        c /= (2.0 * d).sqrt();
    } else if norm == Norm::Forward {
        c /= 2.0 * d;
    }
    c
}

#[cfg(test)]
fn uncertainties<T: Float>() {
    for n in [1, 2, 5, 11, 17] {
        let x: Vec<T> = (0..n)
            .map(|j| T::from_f64(f64::from(u32::try_from(j).unwrap()) - 2.0))
            .collect();
        for kind in KINDS {
            if n == 1 && kind == RealKind::Dct1 {
                continue;
            }
            for norm in NORMS {
                for broadcast in [false, true] {
                    let s: Vec<T> = (0..if broadcast { 1 } else { n })
                        .map(|j| T::from_f64(0.125 * f64::from(u32::try_from(j + 1).unwrap())))
                        .collect();
                    let mut scratch = vec![Complex::ZERO; real_scratch_len(n, kind)];
                    let (mut out, mut plain, mut std_out) =
                        (vec![T::ZERO; n], vec![T::ZERO; n], vec![T::ZERO; n]);
                    real_transform(&x, kind, norm, &mut plain, &mut scratch).unwrap();
                    real_transform_u(&x, &s, kind, norm, &mut out, &mut std_out, &mut scratch)
                        .unwrap();
                    for (a, b) in out.iter().zip(&plain) {
                        assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
                    }
                    for k in 0..n {
                        let want = (0..n)
                            .map(|j| {
                                (coefficient(n, j, k, kind, norm)
                                    * s[if broadcast { 0 } else { j }].to_f64())
                                .powi(2)
                            })
                            .sum::<f64>();
                        let got = std_out[k].to_f64().powi(2);
                        assert!(
                            (got - want).abs() < 256.0 * T::EPSILON.to_f64() * want.max(1.0),
                            "{kind:?} {norm:?} {n} {k}: {got} != {want}"
                        );
                        let value = (0..n)
                            .map(|j| coefficient(n, j, k, kind, norm) * x[j].to_f64())
                            .sum::<f64>();
                        assert!(
                            (out[k].to_f64() - value).abs()
                                < 64.0
                                    * T::EPSILON.to_f64()
                                    * x.iter().map(|v| v.to_f64().abs()).sum::<f64>().max(1.0)
                        );
                    }
                    real_transform_u(
                        &x,
                        &[T::ZERO],
                        kind,
                        norm,
                        &mut out,
                        &mut std_out,
                        &mut scratch,
                    )
                    .unwrap();
                    assert!(std_out.iter().all(|v| v.to_f64() == 0.0));
                }
            }
        }
    }
}

#[test]
fn uncertainty_direct_sum_and_identical_values() {
    uncertainties::<f64>();
    uncertainties::<f32>();
}

#[test]
fn invalid_arguments_name_the_argument_and_preserve_outputs() {
    for kind in KINDS {
        let mut scratch = vec![Complex::ZERO; real_scratch_len(2, kind)];
        let mut out = [9.0; 2];
        for x in [&[][..], &[f64::NAN, 1.0], &[1.0, f64::INFINITY]] {
            assert!(
                real_transform(x, kind, Norm::Backward, &mut out, &mut scratch)
                    .unwrap_err()
                    .to_string()
                    .starts_with('x')
            );
        }
        assert!(
            real_transform(&[1.0, 2.0], kind, Norm::Backward, &mut [], &mut scratch)
                .unwrap_err()
                .to_string()
                .starts_with("out")
        );
        assert!(
            real_transform(&[1.0, 2.0], kind, Norm::Backward, &mut out, &mut [])
                .unwrap_err()
                .to_string()
                .starts_with("scratch")
        );
        let mut std_out = [9.0; 2];
        for s in [
            &[][..],
            &[-1.0],
            &[f64::NAN],
            &[f64::INFINITY],
            &[1.0, 2.0, 3.0],
            &[0.0, -1.0],
            &[0.0, f64::NAN],
            &[0.0, f64::NEG_INFINITY],
        ] {
            assert!(
                real_transform_u(
                    &[1.0, 2.0],
                    s,
                    kind,
                    Norm::Backward,
                    &mut out,
                    &mut std_out,
                    &mut scratch
                )
                .unwrap_err()
                .to_string()
                .starts_with("std_dev")
            );
        }
        assert!(
            real_transform_u(
                &[1.0, 2.0],
                &[1.0],
                kind,
                Norm::Backward,
                &mut out,
                &mut [],
                &mut scratch
            )
            .unwrap_err()
            .to_string()
            .starts_with("std_out")
        );
        assert_eq!(out, [9.0; 2]);
        assert_eq!(std_out, [9.0; 2]);
    }
    let mut scratch = [Complex::ZERO; 32];
    assert!(
        real_transform(
            &[1.0],
            RealKind::Dct1,
            Norm::Backward,
            &mut [0.0],
            &mut scratch
        )
        .unwrap_err()
        .to_string()
        .starts_with('x')
    );
    assert_eq!(real_scratch_len(usize::MAX, RealKind::Dst1), usize::MAX);
}

#[test]
fn buffer_boundaries_for_all_entry_points() {
    for n in 0_usize..=6 {
        let x = vec![1.0; n];
        for kind in KINDS {
            let required = real_scratch_len(n, kind);
            for norm in NORMS {
                for count in [0, n.saturating_sub(1), n, n + 1] {
                    for available in [0, required.saturating_sub(1), required, required + 1] {
                        let mut scratch = vec![Complex::new(f64::NAN, f64::NAN); available];
                        let valid = n >= if kind == RealKind::Dct1 { 2 } else { 1 }
                            && count == n
                            && available >= required;
                        for inverse in [false, true] {
                            let mut out = vec![9.0; count];
                            let result = if inverse {
                                inverse_real_transform(&x, kind, norm, &mut out, &mut scratch)
                            } else {
                                real_transform(&x, kind, norm, &mut out, &mut scratch)
                            };
                            assert_eq!(result.is_ok(), valid);
                            if !valid {
                                assert_eq!(out, vec![9.0; count]);
                            }
                        }
                        let mut out = vec![9.0; count];
                        let mut std_out = vec![9.0; n];
                        let result = real_transform_u(
                            &x,
                            &[0.25],
                            kind,
                            norm,
                            &mut out,
                            &mut std_out,
                            &mut scratch,
                        );
                        assert_eq!(result.is_ok(), valid);
                        if !valid {
                            assert_eq!(out, vec![9.0; count]);
                            assert_eq!(std_out, vec![9.0; n]);
                        }
                    }
                }
            }
        }
    }
}
