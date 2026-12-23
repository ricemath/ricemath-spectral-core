//! Types V to VIII, Hartley, MDCT and Walsh-Hadamard: definition sums, inverses, energy and errors.
#![allow(
    clippy::cast_precision_loss,
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::float_cmp,
    clippy::many_single_char_names,
    clippy::similar_names,
    clippy::cast_possible_truncation,
    reason = "test code with small fixed sizes"
)]

use ricemath_spectral_core::{
    Error, Norm, TrigKind, WalshOrder, hartley, hartley_u, imdct, inverse_hartley,
    inverse_trig_transform, inverse_walsh_hadamard, mdct, trig_transform, trig_transform_u,
    walsh_hadamard,
};

const KINDS: [TrigKind; 8] = [
    TrigKind::Dct5,
    TrigKind::Dct6,
    TrigKind::Dct7,
    TrigKind::Dct8,
    TrigKind::Dst5,
    TrigKind::Dst6,
    TrigKind::Dst7,
    TrigKind::Dst8,
];
const NORMS: [Norm; 3] = [Norm::Backward, Norm::Forward, Norm::Ortho];
const LENGTHS: [usize; 8] = [1, 2, 3, 5, 7, 8, 13, 16];

fn signal(n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| ((i * 7 + 3) % 11) as f64 - 4.5 + 0.25 * i as f64)
        .collect()
}

/// Defining sum with floating-point offsets, unscaled.
fn definition(x: &[f64], kind: TrigKind) -> Vec<f64> {
    let n = x.len() as f64;
    let (m, a, b, sine, sa, sb) = match kind {
        TrigKind::Dct5 => (2.0 * n - 1.0, 0.0, 0.0, false, 0.0, 0.0),
        TrigKind::Dct6 => (2.0 * n - 1.0, 0.5, 0.0, false, 0.0, 0.0),
        TrigKind::Dct7 => (2.0 * n - 1.0, 0.0, 0.5, false, 0.0, 0.0),
        TrigKind::Dct8 => (2.0 * n + 1.0, 0.5, 0.5, false, 0.0, 0.0),
        TrigKind::Dst5 => (2.0 * n + 1.0, 0.0, 0.0, true, 1.0, 1.0),
        TrigKind::Dst6 => (2.0 * n + 1.0, 0.5, 0.0, true, 0.0, 1.0),
        TrigKind::Dst7 => (2.0 * n + 1.0, 0.0, 0.5, true, 1.0, 0.0),
        TrigKind::Dst8 => (2.0 * n - 1.0, 0.5, 0.5, true, 0.0, 0.0),
    };
    (0..x.len())
        .map(|k| {
            x.iter()
                .enumerate()
                .map(|(j, v)| {
                    let t = core::f64::consts::TAU * (j as f64 + a + sa) * (k as f64 + b + sb) / m;
                    v * if sine { t.sin() } else { t.cos() }
                })
                .sum()
        })
        .collect()
}

fn close(a: &[f64], b: &[f64], tol: f64) {
    assert_eq!(a.len(), b.len());
    for (u, v) in a.iter().zip(b) {
        assert!((u - v).abs() <= tol * (1.0 + v.abs()), "{u} != {v}");
    }
}

#[test]
fn trig_matches_definition() {
    for kind in KINDS {
        for n in LENGTHS {
            let x = signal(n);
            let mut out = vec![0.0; n];
            trig_transform(&x, kind, Norm::Backward, &mut out).unwrap();
            close(&out, &definition(&x, kind), 1e-12);
        }
    }
}

#[test]
fn trig_inverse_gives_input() {
    for kind in KINDS {
        for norm in NORMS {
            for n in LENGTHS {
                let x = signal(n);
                let (mut y, mut z) = (vec![0.0; n], vec![0.0; n]);
                trig_transform(&x, kind, norm, &mut y).unwrap();
                inverse_trig_transform(&y, kind, norm, &mut z).unwrap();
                close(&z, &x, 1e-11);
            }
        }
    }
}

#[test]
fn trig_is_linear() {
    for kind in KINDS {
        let (x, y) = (
            signal(7),
            signal(7).iter().rev().copied().collect::<Vec<_>>(),
        );
        let s: Vec<f64> = x.iter().zip(&y).map(|(a, b)| 2.0 * a - 3.0 * b).collect();
        let (mut fx, mut fy, mut fs) = (vec![0.0; 7], vec![0.0; 7], vec![0.0; 7]);
        trig_transform(&x, kind, Norm::Ortho, &mut fx).unwrap();
        trig_transform(&y, kind, Norm::Ortho, &mut fy).unwrap();
        trig_transform(&s, kind, Norm::Ortho, &mut fs).unwrap();
        let e: Vec<f64> = fx.iter().zip(&fy).map(|(a, b)| 2.0 * a - 3.0 * b).collect();
        close(&fs, &e, 1e-12);
    }
}

#[test]
fn trig_uncertainty_matches_unit_responses() {
    let n = 6;
    let x = signal(n);
    let sd: Vec<f64> = (0..n).map(|i| 0.1 + 0.05 * i as f64).collect();
    for kind in KINDS {
        let (mut y, mut u) = (vec![0.0; n], vec![0.0; n]);
        trig_transform_u(&x, &sd, kind, Norm::Backward, &mut y, &mut u).unwrap();
        let mut var = vec![0.0; n];
        for j in 0..n {
            let mut e = vec![0.0; n];
            e[j] = sd[j];
            let mut r = vec![0.0; n];
            trig_transform(&e, kind, Norm::Backward, &mut r).unwrap();
            for (v, q) in var.iter_mut().zip(&r) {
                *v += q * q;
            }
        }
        let want: Vec<f64> = var.iter().map(|v| v.sqrt()).collect();
        close(&u, &want, 1e-12);
    }
}

#[test]
fn trig_errors() {
    let mut out = [0.0; 3];
    let e = trig_transform::<f64>(&[], TrigKind::Dct5, Norm::Backward, &mut []).unwrap_err();
    assert!(matches!(e, Error::Length { name: "x", .. }));
    let e = trig_transform(&[1.0, 2.0], TrigKind::Dct5, Norm::Backward, &mut out).unwrap_err();
    assert!(matches!(e, Error::Length { name: "out", .. }));
    let e = trig_transform(
        &[1.0, f64::NAN],
        TrigKind::Dst8,
        Norm::Backward,
        &mut out[..2],
    )
    .unwrap_err();
    assert!(matches!(e, Error::InvalidInput { name: "x", .. }));
    let (mut o, mut s) = ([0.0; 2], [0.0; 2]);
    let e = trig_transform_u(
        &[1.0, 2.0],
        &[-1.0],
        TrigKind::Dct6,
        Norm::Backward,
        &mut o,
        &mut s,
    )
    .unwrap_err();
    assert!(matches!(
        e,
        Error::InvalidInput {
            name: "std_dev",
            ..
        }
    ));
    let e = trig_transform_u(
        &[1.0, 2.0],
        &[1.0; 3],
        TrigKind::Dct6,
        Norm::Backward,
        &mut o,
        &mut s,
    )
    .unwrap_err();
    assert!(matches!(
        e,
        Error::Length {
            name: "std_dev",
            ..
        }
    ));
    let e = trig_transform_u(
        &[1.0, 2.0],
        &[1.0],
        TrigKind::Dct6,
        Norm::Backward,
        &mut o,
        &mut [0.0],
    )
    .unwrap_err();
    assert!(matches!(
        e,
        Error::Length {
            name: "std_out",
            ..
        }
    ));
}

#[test]
fn hartley_definition_inverse_energy() {
    for n in LENGTHS {
        let x = signal(n);
        let mut y = vec![0.0; n];
        hartley(&x, Norm::Backward, &mut y).unwrap();
        let want: Vec<f64> = (0..n)
            .map(|k| {
                x.iter()
                    .enumerate()
                    .map(|(j, v)| {
                        let t = core::f64::consts::TAU * (j * k) as f64 / n as f64;
                        v * (t.cos() + t.sin())
                    })
                    .sum()
            })
            .collect();
        close(&y, &want, 1e-12);
        for norm in NORMS {
            let (mut f, mut z) = (vec![0.0; n], vec![0.0; n]);
            hartley(&x, norm, &mut f).unwrap();
            inverse_hartley(&f, norm, &mut z).unwrap();
            close(&z, &x, 1e-12);
        }
        let mut o = vec![0.0; n];
        hartley(&x, Norm::Ortho, &mut o).unwrap();
        let (ex, eo): (f64, f64) = (x.iter().map(|v| v * v).sum(), o.iter().map(|v| v * v).sum());
        assert!((ex - eo).abs() <= 1e-10 * ex);
    }
    let (mut o, mut s) = ([0.0; 2], [0.0; 2]);
    hartley_u(&[1.0, 2.0], &[0.5], Norm::Backward, &mut o, &mut s).unwrap();
    assert!((s[0] - (0.5f64 * 0.5 * 2.0).sqrt()).abs() < 1e-12);
    assert!(hartley::<f64>(&[], Norm::Backward, &mut []).is_err());
    assert!(hartley(&[f64::INFINITY], Norm::Backward, &mut [0.0]).is_err());
}

#[test]
fn walsh_hadamard_rows_inverse_energy() {
    let x = [1.0, 2.0, 3.0, 4.0];
    let (mut nat, mut seq) = ([0.0; 4], [0.0; 4]);
    walsh_hadamard(&x, WalshOrder::Natural, Norm::Backward, &mut nat).unwrap();
    walsh_hadamard(&x, WalshOrder::Sequency, Norm::Backward, &mut seq).unwrap();
    assert_eq!(nat, [10.0, -2.0, -4.0, 0.0]);
    assert_eq!(seq, [10.0, -4.0, 0.0, -2.0]);
    for order in [WalshOrder::Natural, WalshOrder::Sequency] {
        for n in [1usize, 2, 4, 8, 16, 32, 64] {
            let x = signal(n);
            for norm in NORMS {
                let (mut y, mut z) = (vec![0.0; n], vec![0.0; n]);
                walsh_hadamard(&x, order, norm, &mut y).unwrap();
                inverse_walsh_hadamard(&y, order, norm, &mut z).unwrap();
                close(&z, &x, 1e-12);
            }
            let mut o = vec![0.0; n];
            walsh_hadamard(&x, order, Norm::Ortho, &mut o).unwrap();
            let (ex, eo): (f64, f64) =
                (x.iter().map(|v| v * v).sum(), o.iter().map(|v| v * v).sum());
            assert!((ex - eo).abs() <= 1e-10 * ex.max(1.0));
        }
    }
    let e = walsh_hadamard(
        &[1.0; 3],
        WalshOrder::Natural,
        Norm::Backward,
        &mut [0.0; 3],
    )
    .unwrap_err();
    assert!(matches!(e, Error::InvalidInput { name: "x", .. }));
    assert!(
        walsh_hadamard(
            &[1.0; 4],
            WalshOrder::Natural,
            Norm::Backward,
            &mut [0.0; 2]
        )
        .is_err()
    );
    assert!(walsh_hadamard::<f64>(&[], WalshOrder::Natural, Norm::Backward, &mut []).is_err());
}

#[test]
fn mdct_matches_definition_and_overlap_add_restores() {
    let n = 8;
    let window: Vec<f64> = (0..2 * n)
        .map(|i| (core::f64::consts::PI * (i as f64 + 0.5) / (2 * n) as f64).sin())
        .collect();
    let total = 5 * n;
    let sig = signal(total);
    let mut acc = vec![0.0; total];
    for b in 0..4 {
        let block = &sig[b * n..b * n + 2 * n];
        let mut c = vec![0.0; n];
        mdct(block, &window, &mut c).unwrap();
        if b == 0 {
            let want: Vec<f64> = (0..n)
                .map(|k| {
                    (0..2 * n)
                        .map(|i| {
                            window[i]
                                * block[i]
                                * (core::f64::consts::PI / n as f64
                                    * (i as f64 + 0.5 + n as f64 / 2.0)
                                    * (k as f64 + 0.5))
                                    .cos()
                        })
                        .sum()
                })
                .collect();
            close(&c, &want, 1e-12);
        }
        let mut y = vec![0.0; 2 * n];
        imdct(&c, &window, &mut y).unwrap();
        for (a, v) in acc[b * n..].iter_mut().zip(&y) {
            *a += v;
        }
    }
    close(&acc[n..4 * n], &sig[n..4 * n], 1e-12);
}

#[test]
fn mdct_errors() {
    let w = [1.0; 4];
    let mut o = [0.0; 2];
    assert!(matches!(
        mdct(&[1.0; 3], &w[..3], &mut o).unwrap_err(),
        Error::InvalidInput { name: "x", .. }
    ));
    assert!(matches!(
        mdct(&[1.0; 4], &w[..2], &mut o).unwrap_err(),
        Error::Length { name: "window", .. }
    ));
    assert!(matches!(
        mdct(&[1.0; 4], &w, &mut [0.0; 3]).unwrap_err(),
        Error::Length { name: "out", .. }
    ));
    assert!(mdct(&[1.0, f64::NAN, 1.0, 1.0], &w, &mut o).is_err());
    assert!(mdct::<f64>(&[], &[], &mut []).is_err());
    assert!(imdct(&[1.0, 2.0], &w, &mut [0.0; 3]).is_err());
    assert!(imdct::<f64>(&[], &[], &mut []).is_err());
}
