//! Types V to VIII, Hartley, MDCT and Walsh-Hadamard: definition sums, inverses, energy and errors.

#[cfg(test)]
mod common;

use ricemath_spectral_core::{
    Complex, Error, Float, Norm, RealKind as TrigKind, WalshOrder, hartley, hartley_u, imdct,
    inverse_hartley, inverse_real_transform, inverse_walsh_hadamard, mdct, real_transform,
    real_transform_u, walsh_hadamard,
};

#[cfg(test)]
fn no_scratch() -> [Complex<f64>; 0] {
    []
}

#[cfg(test)]
fn trig_transform(x: &[f64], k: TrigKind, n: Norm, out: &mut [f64]) -> Result<(), Error> {
    real_transform(x, k, n, out, &mut no_scratch())
}

#[cfg(test)]
fn inverse_trig_transform(x: &[f64], k: TrigKind, n: Norm, out: &mut [f64]) -> Result<(), Error> {
    inverse_real_transform(x, k, n, out, &mut no_scratch())
}

#[cfg(test)]
fn trig_transform_u(
    x: &[f64],
    sd: &[f64],
    k: TrigKind,
    n: Norm,
    out: &mut [f64],
    so: &mut [f64],
) -> Result<(), Error> {
    real_transform_u(x, sd, k, n, out, so, &mut no_scratch())
}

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

#[cfg(test)]
fn fl(v: usize) -> f64 {
    f64::from(u32::try_from(v).unwrap())
}

#[cfg(test)]
fn signal(n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| fl((i * 7 + 3) % 11) - 4.5 + 0.25 * fl(i))
        .collect()
}

/// Defining sum with floating-point offsets, unscaled.
#[cfg(test)]
fn definition(x: &[f64], kind: TrigKind) -> Vec<f64> {
    let n = fl(x.len());
    let (m, a, b, sine, sa, sb) = match kind {
        TrigKind::Dct5 => (2.0 * n - 1.0, 0.0, 0.0, false, 0.0, 0.0),
        TrigKind::Dct6 => (2.0 * n - 1.0, 0.5, 0.0, false, 0.0, 0.0),
        TrigKind::Dct7 => (2.0 * n - 1.0, 0.0, 0.5, false, 0.0, 0.0),
        TrigKind::Dct8 => (2.0 * n + 1.0, 0.5, 0.5, false, 0.0, 0.0),
        TrigKind::Dst5 => (2.0 * n + 1.0, 0.0, 0.0, true, 1.0, 1.0),
        TrigKind::Dst6 => (2.0 * n + 1.0, 0.5, 0.0, true, 0.0, 1.0),
        TrigKind::Dst7 => (2.0 * n + 1.0, 0.0, 0.5, true, 1.0, 0.0),
        TrigKind::Dst8 => (2.0 * n - 1.0, 0.5, 0.5, true, 0.0, 0.0),
        _ => (1.0, 0.0, 0.0, false, 0.0, 0.0), // types I to IV: tests/cosine.rs
    };
    (0..x.len())
        .map(|k| {
            x.iter()
                .enumerate()
                .map(|(j, v)| {
                    let t = core::f64::consts::TAU * (fl(j) + a + sa) * (fl(k) + b + sb) / m;
                    v * if sine { t.sin() } else { t.cos() }
                })
                .sum()
        })
        .collect()
}

#[cfg(test)]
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
    let sd: Vec<f64> = (0..n).map(|i| 0.1 + 0.05 * fl(i)).collect();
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
    let e = trig_transform(&[], TrigKind::Dct5, Norm::Backward, &mut []).unwrap_err();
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
                        let t = core::f64::consts::TAU * fl(j * k) / fl(n);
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
        .map(|i| (core::f64::consts::PI * (fl(i) + 0.5) / fl(2 * n)).sin())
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
                                * (core::f64::consts::PI / fl(n)
                                    * (fl(i) + 0.5 + fl(n) / 2.0)
                                    * (fl(k) + 0.5))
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

// Limits are in epsilon times the generated row scale. See the three transform specs.
const _: fn(&str) -> Vec<common::Row> = common::rows;
const HARTLEY_FACTOR: f64 = 64.0;
const MDCT_FACTOR: f64 = 64.0;
const WALSH_FACTOR: f64 = 8.0;

#[cfg(test)]
fn fixture_values<T: Float>(text: &str) -> Vec<T> {
    common::list::<f64>(text)
        .into_iter()
        .map(T::from_f64)
        .collect()
}

#[cfg(test)]
fn trig_rows(name: &str) -> Vec<common::Row> {
    let found: Vec<common::Row> = include_str!("fixtures/trig.tsv")
        .lines()
        .skip(2)
        .filter_map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            assert_eq!(fields.len(), 5);
            (fields[0] == name).then(|| common::Row {
                args: fields[1].split(';').collect(),
                error: fields[2],
                value: fields[3],
                scale: fields[4],
            })
        })
        .collect();
    assert!(!found.is_empty(), "no trig fixtures for {name}");
    found
}

#[cfg(test)]
fn replay_trig<T: Float>(name: &str, factor: f64) {
    let rows = trig_rows(name);
    assert!(rows.iter().any(|r| r.error.is_empty()));
    assert!(rows.iter().any(|r| !r.error.is_empty()));
    for row in rows {
        let norm = match row.args[0] {
            "backward" => Norm::Backward,
            "forward" => Norm::Forward,
            "ortho" => Norm::Ortho,
            other => panic!("unknown norm {other}"),
        };
        let order = match row.args[1] {
            "natural" => WalshOrder::Natural,
            "sequency" => WalshOrder::Sequency,
            other => panic!("unknown order {other}"),
        };
        let x = fixture_values::<T>(row.args[2]);
        let aux = fixture_values::<T>(row.args[3]);
        let mut out = vec![T::from_f64(123.0); row.args[4].parse().unwrap()];
        let mut std_out = vec![T::ZERO; x.len()];
        let result = match name {
            "hartley" => hartley(&x, norm, &mut out),
            "inverse_hartley" => inverse_hartley(&x, norm, &mut out),
            "hartley_u" => hartley_u(&x, &aux, norm, &mut out, &mut std_out),
            "mdct" => mdct(&x, &aux, &mut out),
            "imdct" => imdct(&x, &aux, &mut out),
            "walsh_hadamard" => walsh_hadamard(&x, order, norm, &mut out),
            "inverse_walsh_hadamard" => inverse_walsh_hadamard(&x, order, norm, &mut out),
            _ => panic!("unknown function {name}"),
        };
        if row.error.is_empty() {
            result.unwrap();
            if name == "hartley_u" {
                out.extend(std_out);
            }
            let expected = common::list::<f64>(row.value);
            assert_eq!(out.len(), expected.len());
            let limit = factor * T::EPSILON.to_f64() * row.scale.parse::<f64>().unwrap();
            for (got, want) in out.iter().zip(expected) {
                assert!(
                    (got.to_f64() - want).abs() <= limit,
                    "{name} {:?}: {got} != {want}; limit {limit}",
                    row.args
                );
            }
        } else {
            let error = result.unwrap_err();
            let (kind, arg) = match error {
                Error::Length { name, .. } => ("length", name),
                Error::InvalidInput { name, .. } => ("invalid_input", name),
                other => panic!("unexpected error {other}"),
            };
            assert_eq!(format!("{kind}:{arg}"), row.error);
        }
    }
}

#[test]
fn generated_trig_fixtures() {
    replay_trig::<f32>("hartley", HARTLEY_FACTOR);
    replay_trig::<f64>("hartley", HARTLEY_FACTOR);
    replay_trig::<f32>("inverse_hartley", HARTLEY_FACTOR);
    replay_trig::<f64>("inverse_hartley", HARTLEY_FACTOR);
    replay_trig::<f32>("hartley_u", HARTLEY_FACTOR);
    replay_trig::<f64>("hartley_u", HARTLEY_FACTOR);
    replay_trig::<f32>("mdct", MDCT_FACTOR);
    replay_trig::<f64>("mdct", MDCT_FACTOR);
    replay_trig::<f32>("imdct", MDCT_FACTOR);
    replay_trig::<f64>("imdct", MDCT_FACTOR);
    replay_trig::<f32>("walsh_hadamard", WALSH_FACTOR);
    replay_trig::<f64>("walsh_hadamard", WALSH_FACTOR);
    replay_trig::<f32>("inverse_walsh_hadamard", WALSH_FACTOR);
    replay_trig::<f64>("inverse_walsh_hadamard", WALSH_FACTOR);
}

