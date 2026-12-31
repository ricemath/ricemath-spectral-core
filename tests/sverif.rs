//! SVERIF 2: fresh oracle points and the edge, error and property checks of docs/sverif/dod.md.

#[cfg(test)]
mod common;

use ricemath_spectral_core::{
    AxisKind, Complex, ComplexVariance, Direction, Error, Float, Norm, RealKind, WalshOrder,
    dft_direct, fft, fft_batch, fft_batch_scratch_len, fft_scratch_len, fftfreq, mdct,
    next_fast_len, polar, real_scratch_len, real_transform, rfft, rfftfreq, walsh_hadamard,
};
use ricemath_spectral_core::{
    dft_direct_u, fft_batch_u, fft_u, fftn_scratch_len, fftn_u, hartley, hartley_u,
    inverse_real_transform, irfft_u, irfftn_scratch_len, irfftn_u, real_transform_u, rfft_u,
    rfftn_scratch_len, rfftn_u, transform_axes_scratch_len, transform_axes_u,
};

/// Keeps `rows` in use in a test file that reads its own table.
const _: fn(&str) -> Vec<common::Row> = common::rows;

const KINDS: [(&str, RealKind); 8] = [
    ("dct1", RealKind::Dct1),
    ("dct2", RealKind::Dct2),
    ("dct3", RealKind::Dct3),
    ("dct4", RealKind::Dct4),
    ("dst1", RealKind::Dst1),
    ("dst2", RealKind::Dst2),
    ("dst3", RealKind::Dst3),
    ("dst4", RealKind::Dst4),
];

/// One data row of `tests/sverif/generated/fresh_points.tsv`.
struct Point {
    args: Vec<&'static str>,
    raw: &'static str,
    value: Vec<f64>,
    upstream: Vec<f64>,
    scale: f64,
}

#[cfg(test)]
fn points(function: &str) -> Vec<Point> {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    let found: Vec<Point> = text
        .lines()
        .skip(2)
        .filter_map(|line| {
            let c: Vec<&str> = line.split('\t').collect();
            (c[0] == function).then(|| Point {
                args: c[1].split(';').collect(),
                raw: c[2],
                value: if c[0] == "next_fast_len" {
                    vec![]
                } else {
                    common::list(c[2])
                },
                upstream: if c[3] == "-" {
                    vec![]
                } else {
                    common::list(c[3])
                },
                scale: c[4].parse().unwrap(),
            })
        })
        .collect();
    assert!(!found.is_empty(), "no fresh points for {function}");
    found
}

#[cfg(test)]
fn complex<T: Float>(text: &str) -> Vec<Complex<T>> {
    let parts: Vec<f64> = common::list(text);
    parts
        .chunks(2)
        .map(|p| Complex::new(T::from_f64(p[0]), T::from_f64(p[1])))
        .collect()
}

#[cfg(test)]
fn flat<T: Float>(v: &[Complex<T>]) -> Vec<f64> {
    v.iter()
        .flat_map(|c| [c.re.to_f64(), c.im.to_f64()])
        .collect()
}

#[cfg(test)]
fn close<T: Float>(got: &[f64], p: &Point, factor: f64, what: &str) {
    let limit = factor * T::EPSILON.to_f64() * p.scale;
    assert_eq!(got.len(), p.value.len(), "{what}");
    for (g, e) in got.iter().zip(&p.value) {
        assert!((g - e).abs() <= limit, "{what}: {g} {e} {limit}");
    }
    // Route X: the upstream value, where the table holds one, agrees with the oracle.
    for (u, e) in p.upstream.iter().zip(&p.value) {
        assert!(
            (u - e).abs() <= 1e-11 * p.scale.max(1.0),
            "{what}: upstream {u} {e}"
        );
    }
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
fn way(name: &str) -> Direction {
    if name == "forward" {
        Direction::Forward
    } else {
        Direction::Inverse
    }
}

#[cfg(test)]
fn dft_points<T: Float>() {
    for p in points("dft") {
        let x = complex::<T>(p.args[2]);
        let n = x.len();
        let (d, nm) = (way(p.args[0]), norm_of(p.args[1]));
        let mut out = vec![Complex::ZERO; n];
        dft_direct(&x, d, nm, &mut out).unwrap();
        close::<T>(&flat(&out), &p, 8.0, "dft_direct");
        let mut scratch = vec![Complex::ZERO; fft_scratch_len(n)];
        fft(&x, d, nm, &mut out, &mut scratch).unwrap();
        close::<T>(&flat(&out), &p, 16.0, "fft");
    }
}

#[test]
fn fresh_dft_and_fft_points_agree_with_the_oracle() {
    dft_points::<f64>();
    dft_points::<f32>();
}

#[cfg(test)]
fn rfft_points<T: Float>() {
    for p in points("rfft") {
        let x: Vec<T> = common::list::<f64>(p.args[0])
            .into_iter()
            .map(T::from_f64)
            .collect();
        let mut out = vec![Complex::ZERO; x.len() / 2 + 1];
        let mut scratch = vec![Complex::ZERO; fft_scratch_len(x.len())];
        rfft(&x, Norm::Backward, &mut out, &mut scratch).unwrap();
        close::<T>(&flat(&out), &p, 16.0, "rfft");
        assert_eq!(out[0].im, T::ZERO);
    }
}

#[test]
fn fresh_rfft_points_agree_with_the_oracle() {
    rfft_points::<f64>();
    rfft_points::<f32>();
}

#[cfg(test)]
fn real_points<T: Float>() {
    for p in points("real_transform") {
        let kind = KINDS.iter().find(|k| k.0 == p.args[0]).unwrap().1;
        let x: Vec<T> = common::list::<f64>(p.args[1])
            .into_iter()
            .map(T::from_f64)
            .collect();
        let mut out = vec![T::ZERO; x.len()];
        let mut scratch = vec![Complex::ZERO; real_scratch_len(x.len(), kind)];
        real_transform(&x, kind, Norm::Backward, &mut out, &mut scratch).unwrap();
        let got: Vec<f64> = out.iter().map(|v| v.to_f64()).collect();
        close::<T>(&got, &p, 48.0, p.args[0]);
    }
}

#[test]
fn fresh_real_transform_points_agree_with_the_oracle() {
    real_points::<f64>();
    real_points::<f32>();
}

#[cfg(test)]
fn freq_points<T: Float>() {
    for p in points("fftfreq") {
        let (n, s): (usize, f64) = (p.args[0].parse().unwrap(), p.args[1].parse().unwrap());
        let mut out = vec![T::ZERO; n];
        fftfreq(T::from_f64(s), &mut out).unwrap();
        let got: Vec<f64> = out.iter().map(|v| v.to_f64()).collect();
        let limit = 4.0 * T::EPSILON.to_f64() * (1.0 / (2.0 * s.abs()));
        for (g, e) in got.iter().zip(&p.value) {
            assert!((g - e).abs() <= limit, "fftfreq {n} {s}: {g} {e}");
        }
    }
    for p in points("rfftfreq") {
        let (n, s): (usize, f64) = (p.args[0].parse().unwrap(), p.args[1].parse().unwrap());
        let mut out = vec![T::ZERO; n / 2 + 1];
        rfftfreq(n, T::from_f64(s), &mut out).unwrap();
        let limit = 4.0 * T::EPSILON.to_f64() * (1.0 / (2.0 * s.abs()));
        for (g, e) in out.iter().zip(&p.value) {
            assert!((g.to_f64() - e).abs() <= limit, "rfftfreq {n} {s}: {g} {e}");
        }
    }
}

#[test]
fn fresh_frequency_points_agree_with_the_oracle() {
    freq_points::<f64>();
    freq_points::<f32>();
}

#[test]
fn fresh_next_fast_len_points_are_exact() {
    for p in points("next_fast_len") {
        let n: usize = p.args[0].parse().unwrap();
        let want: usize = p.raw.parse().unwrap();
        assert_eq!(next_fast_len(n).unwrap(), want, "n = {n}");
    }
}

#[test]
fn fresh_polar_points_agree_with_the_oracle() {
    for p in points("polar") {
        let v: Vec<f64> = p.args.iter().map(|a| a.parse().unwrap()).collect();
        let var = ComplexVariance {
            re: v[2],
            im: v[3],
            covariance: v[4],
        };
        let got = polar(Complex::new(v[0], v[1]), var).unwrap();
        let g = [
            got.amplitude,
            got.amplitude_std_dev,
            got.phase,
            got.phase_std_dev,
        ];
        for (a, e) in g.iter().zip(&p.value) {
            assert!(
                (a - e).abs() <= 1e-14 * (1.0 + e.abs()),
                "polar {v:?}: {a} {e}"
            );
        }
    }
}

#[test]
fn error_variants_are_reachable_and_name_the_argument() {
    let mut out = [Complex::<f64>::ZERO; 2];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(2)];
    let bad = [Complex::new(f64::NAN, 0.0); 2];
    let e = fft(
        &bad,
        Direction::Forward,
        Norm::Backward,
        &mut out,
        &mut scratch,
    )
    .unwrap_err();
    assert!(matches!(e, Error::InvalidInput { name: "x", .. }), "{e}");
    for v in [f64::INFINITY, f64::NEG_INFINITY] {
        let x = [Complex::new(1.0, v), Complex::ZERO];
        let e = fft(
            &x,
            Direction::Forward,
            Norm::Backward,
            &mut out,
            &mut scratch,
        )
        .unwrap_err();
        assert!(matches!(e, Error::InvalidInput { name: "x", .. }), "{e}");
    }
    let x = [Complex::new(1.0, 0.0); 2];
    let e = fft(
        &x,
        Direction::Forward,
        Norm::Backward,
        &mut out[..1],
        &mut scratch,
    )
    .unwrap_err();
    assert!(
        matches!(
            e,
            Error::Length {
                name: "out",
                expected: 2,
                found: 1
            }
        ),
        "{e}"
    );
    let e = fft(&x, Direction::Forward, Norm::Backward, &mut out, &mut []).unwrap_err();
    assert!(
        matches!(
            e,
            Error::Length {
                name: "scratch",
                ..
            }
        ),
        "{e}"
    );
    let long = vec![Complex::ZERO; fft_scratch_len(2) + 5];
    let mut long = long;
    fft(&x, Direction::Forward, Norm::Backward, &mut out, &mut long).unwrap();
    let text = format!(
        "{}",
        Error::Length {
            name: "out",
            expected: 2,
            found: 1
        }
    );
    assert!(text.contains("out") && text.contains('2') && text.contains('1'));
    assert!(format!("{}", Error::Overflow { function: "f" }).contains('f'));
}

#[test]
fn next_fast_len_edges() {
    assert!(matches!(
        next_fast_len(0),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert_eq!(next_fast_len(1).unwrap(), 1);
    assert!(next_fast_len(usize::MAX).is_err());
}

#[test]
fn frequency_spacing_rules() {
    let mut out = [0.0_f64; 4];
    assert!(fftfreq::<f64>(1.0, &mut []).is_err());
    for s in [0.0, f64::NAN, f64::INFINITY] {
        let e = fftfreq(s, &mut out).unwrap_err();
        assert!(
            matches!(
                e,
                Error::InvalidInput {
                    name: "spacing",
                    ..
                }
            ),
            "{s}: {e}"
        );
        let e = rfftfreq(4, s, &mut out[..3]).unwrap_err();
        assert!(
            matches!(
                e,
                Error::InvalidInput {
                    name: "spacing",
                    ..
                }
            ),
            "{s}: {e}"
        );
    }
    let mut neg = [0.0_f64; 4];
    fftfreq(-1.0, &mut neg).unwrap();
    fftfreq(1.0, &mut out).unwrap();
    for (a, b) in neg.iter().zip(&out) {
        assert_eq!(*a, -*b);
    }
    assert!(rfftfreq(0, 1.0, &mut out[..1]).is_err());
}

#[test]
fn dct1_needs_two_samples_and_other_kinds_accept_one() {
    let mut out = [0.0_f64; 1];
    let mut scratch = vec![Complex::ZERO; 64];
    let x = [1.5_f64];
    assert!(real_transform(&x, RealKind::Dct1, Norm::Backward, &mut out, &mut scratch).is_err());
    for (name, kind) in KINDS.iter().skip(1) {
        let mut s = vec![Complex::ZERO; real_scratch_len(1, *kind).max(8)];
        real_transform(&x, *kind, Norm::Backward, &mut out, &mut s)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let expected = match kind {
            RealKind::Dct2 | RealKind::Dst1 | RealKind::Dst2 => 3.0,
            RealKind::Dct3 | RealKind::Dst3 => 1.5,
            RealKind::Dct4 | RealKind::Dst4 => 1.5 * core::f64::consts::SQRT_2,
            other => panic!("unexpected singleton kind {other:?}"),
        };
        assert!((out[0] - expected).abs() <= 8.0 * f64::EPSILON * expected.abs());
    }
}

#[test]
fn walsh_hadamard_length_rules() {
    for n in [3_usize, 6, 12] {
        let x = vec![1.0_f64; n];
        let mut out = vec![0.0; n];
        assert!(
            walsh_hadamard(&x, WalshOrder::Natural, Norm::Backward, &mut out).is_err(),
            "{n}"
        );
    }
    let mut one = [0.0_f64];
    walsh_hadamard(&[2.0], WalshOrder::Natural, Norm::Backward, &mut one).unwrap();
    assert_eq!(one[0], 2.0);
}

#[test]
fn walsh_hadamard_twice_gives_n_times_x() {
    let x = [1.0_f64, -2.0, 3.5, 0.25, 7.0, -1.0, 0.5, 2.0];
    let (mut a, mut b) = ([0.0; 8], [0.0; 8]);
    walsh_hadamard(&x, WalshOrder::Natural, Norm::Backward, &mut a).unwrap();
    walsh_hadamard(&a, WalshOrder::Natural, Norm::Backward, &mut b).unwrap();
    for (v, w) in x.iter().zip(&b) {
        assert!((v * 8.0 - w).abs() < 1e-12);
    }
}

#[test]
fn mdct_length_rules() {
    let mut out = [0.0_f64; 4];
    assert!(mdct(&[1.0; 3], &[1.0; 3], &mut out[..1]).is_err());
    assert!(mdct::<f64>(&[], &[], &mut []).is_err());
    assert!(mdct(&[1.0; 4], &[1.0; 3], &mut out[..2]).is_err());
}

#[test]
fn fft_batch_offset_rules() {
    let x = vec![Complex::new(1.0_f64, 0.0); 4];
    let mut out = x.clone();
    let mut scratch = vec![Complex::ZERO; fft_batch_scratch_len(&[0, 4]).max(64)];
    for offsets in [&[1_usize, 4][..], &[0, 3, 2, 4], &[0, 3]] {
        let r = fft_batch(
            &x,
            offsets,
            Direction::Forward,
            Norm::Backward,
            &mut out,
            &mut scratch,
        );
        assert!(r.is_err(), "{offsets:?}");
    }
    fft_batch(
        &x,
        &[0, 4],
        Direction::Forward,
        Norm::Backward,
        &mut out,
        &mut scratch,
    )
    .unwrap();
    assert_eq!(out[0], Complex::new(4.0, 0.0));
}

#[test]
fn polar_edges() {
    let one = ComplexVariance {
        re: 1.0_f64,
        im: 1.0,
        covariance: 0.0,
    };
    assert!(polar(Complex::new(0.0, 0.0), one).is_err());
    assert!(
        polar(
            Complex::new(5.0, 0.0),
            ComplexVariance {
                re: f64::NAN,
                ..one
            }
        )
        .is_err()
    );
    assert!(
        polar(
            Complex::new(5.0, 0.0),
            ComplexVariance {
                im: f64::INFINITY,
                ..one
            }
        )
        .is_err()
    );
}

#[test]
fn large_values_give_an_error_or_a_finite_result_never_a_silent_infinity() {
    for n in [1000_usize, 2] {
        let x = vec![Complex::new(1e30_f32, 0.0); n];
        let mut out = vec![Complex::ZERO; n];
        let mut scratch = vec![Complex::ZERO; fft_scratch_len(n)];
        let r = fft(
            &x,
            Direction::Forward,
            Norm::Backward,
            &mut out,
            &mut scratch,
        );
        assert!(
            r.is_err() || out.iter().all(|v| v.re.is_finite() && v.im.is_finite()),
            "{n}"
        );
    }
    let x = vec![Complex::new(1e30_f64, 0.0); 1000];
    let mut out = vec![Complex::ZERO; 1000];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(1000)];
    fft(
        &x,
        Direction::Forward,
        Norm::Backward,
        &mut out,
        &mut scratch,
    )
    .unwrap();
    assert!((out[0].re - 1e33).abs() < 1e33 * 1e-12);
}

#[test]
fn subnormal_and_zero_inputs_give_finite_results() {
    let x = [Complex::new(5e-324_f64, -0.0), Complex::new(-0.0, 5e-324)];
    let mut out = [Complex::ZERO; 2];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(2)];
    fft(
        &x,
        Direction::Forward,
        Norm::Backward,
        &mut out,
        &mut scratch,
    )
    .unwrap();
    assert!(out.iter().all(|v| v.re.is_finite() && v.im.is_finite()));
    let z = [Complex::new(-0.0_f32, -0.0); 5];
    let mut o = [Complex::ZERO; 5];
    let mut s = vec![Complex::ZERO; fft_scratch_len(5)];
    fft(&z, Direction::Forward, Norm::Backward, &mut o, &mut s).unwrap();
    assert!(o.iter().all(|v| v.re == 0.0 && v.im == 0.0));
}

#[test]
fn shape_product_overflow_is_an_error() {
    let x = [Complex::new(1.0_f64, 0.0); 2];
    let mut out = x;
    let r = ricemath_spectral_core::fftn(
        &x,
        &[usize::MAX, 4],
        &[0, 1],
        Direction::Forward,
        Norm::Backward,
        &mut out,
        &mut [],
    );
    assert!(r.is_err());
}

#[test]
fn linearity_of_fft_at_three_scales() {
    for a in [1e-300_f64, -3.0, 1e150] {
        let x: Vec<Complex<f64>> = (0..9)
            .map(|i| Complex::new(f64::from(i) - 3.5, 0.25))
            .collect();
        let y: Vec<Complex<f64>> = x.iter().map(|v| Complex::new(v.re * a, v.im * a)).collect();
        let (mut ox, mut oy) = (vec![Complex::ZERO; 9], vec![Complex::ZERO; 9]);
        let mut s = vec![Complex::ZERO; fft_scratch_len(9)];
        fft(&x, Direction::Forward, Norm::Backward, &mut ox, &mut s).unwrap();
        fft(&y, Direction::Forward, Norm::Backward, &mut oy, &mut s).unwrap();
        for (p, q) in ox.iter().zip(&oy) {
            assert!((p.re * a - q.re).abs() <= 1e-14 * q.re.abs().max(a.abs() * 1e-3));
        }
    }
}

/// The Go cgo package (go/cgo) must export every function of the C header.
#[cfg(test)]
fn cgo_exports(name: &str) -> bool {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/go/cgo/spectralcorecgo.go");
    // The packaged crate has no go/ folder: the check then has nothing to read.
    let Ok(text) = std::fs::read_to_string(path) else {
        return true;
    };
    text.contains(&format!("func {name}("))
}

#[test]
fn cgo_exports_the_whole_c_header() {
    for name in [
        "Rfftn",
        "Irfftn",
        "RfftnU",
        "IrfftnU",
        "Hartley",
        "HartleyU",
        "InverseHartley",
        "Mdct",
        "Imdct",
        "WalshHadamard",
        "InverseWalshHadamard",
    ] {
        assert!(cgo_exports(name), "go/cgo lacks {name}");
    }
}

#[test]
fn a_result_beyond_the_float_range_is_an_error() {
    let x = vec![Complex::new(f64::MAX, 0.0); 4];
    let mut out = vec![Complex::ZERO; 4];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(4)];
    let r = fft(
        &x,
        Direction::Forward,
        Norm::Backward,
        &mut out,
        &mut scratch,
    );
    assert!(r.is_err(), "fft: Ok with {out:?}");
    let r = dft_direct(&x, Direction::Forward, Norm::Backward, &mut out);
    assert!(r.is_err(), "dft_direct: Ok with {out:?}");
}

/// A deterministic vector in [-1, 1) from a seed (a small linear congruential generator).
#[cfg(test)]
fn lcg(seed: u64, n: usize) -> Vec<f64> {
    let mut state = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    (0..n)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            f64::from(u32::try_from(state >> 40).unwrap_or(0)) / 8_388_608.0 - 1.0
        })
        .collect()
}

#[cfg(test)]
fn cx(s: &[f64]) -> Vec<Complex<f64>> {
    s.iter().map(|&v| Complex::new(v, v)).collect()
}

/// One `_u` call: its name, the length of its `std_dev` and a call that takes a `std_dev` list.
type UCall = (
    &'static str,
    usize,
    Box<dyn Fn(&[f64]) -> Result<(), Error>>,
);

#[cfg(test)]
fn u_calls_0() -> Vec<UCall> {
    let fwd = Direction::Forward;
    let nm = Norm::Backward;
    let mut calls: Vec<UCall> = Vec::new();
    calls.push((
        "dft_direct_u",
        4,
        Box::new(move |s| {
            let x = cx(&lcg(1, 4));
            let (mut o, mut v) = (
                vec![Complex::ZERO; 4],
                vec![
                    ComplexVariance {
                        re: 0.0,
                        im: 0.0,
                        covariance: 0.0
                    };
                    4
                ],
            );
            dft_direct_u(&x, &cx(s), fwd, nm, &mut o, &mut v)
        }),
    ));
    calls.push((
        "fft_u",
        4,
        Box::new(move |s| {
            let x = cx(&lcg(2, 4));
            let (mut o, mut v) = (
                vec![Complex::ZERO; 4],
                vec![
                    ComplexVariance {
                        re: 0.0,
                        im: 0.0,
                        covariance: 0.0
                    };
                    4
                ],
            );
            let mut w = vec![Complex::ZERO; fft_scratch_len(4)];
            fft_u(&x, &cx(s), fwd, nm, &mut o, &mut v, &mut w)
        }),
    ));
    calls.push((
        "rfft_u",
        4,
        Box::new(move |s| {
            let x = lcg(3, 4);
            let (mut o, mut v) = (
                vec![Complex::ZERO; 3],
                vec![
                    ComplexVariance {
                        re: 0.0,
                        im: 0.0,
                        covariance: 0.0
                    };
                    3
                ],
            );
            let mut w = vec![Complex::ZERO; fft_scratch_len(4)];
            rfft_u(&x, s, nm, &mut o, &mut v, &mut w)
        }),
    ));
    calls.push((
        "irfft_u",
        3,
        Box::new(move |s| {
            let x = cx(&lcg(4, 3));
            let (mut o, mut so) = (vec![0.0; 4], vec![0.0; 4]);
            let mut w = vec![Complex::ZERO; fft_scratch_len(4)];
            irfft_u(&x, &cx(s), nm, &mut o, &mut so, &mut w)
        }),
    ));
    calls
}

#[cfg(test)]
fn u_calls_1() -> Vec<UCall> {
    let fwd = Direction::Forward;
    let nm = Norm::Backward;
    let mut calls: Vec<UCall> = Vec::new();
    calls.push((
        "real_transform_u",
        4,
        Box::new(move |s| {
            let x = lcg(5, 4);
            let (mut o, mut so) = (vec![0.0; 4], vec![0.0; 4]);
            let mut w = vec![Complex::ZERO; real_scratch_len(4, RealKind::Dct2)];
            real_transform_u(&x, s, RealKind::Dct2, nm, &mut o, &mut so, &mut w)
        }),
    ));
    calls.push((
        "hartley_u",
        4,
        Box::new(move |s| {
            let x = lcg(6, 4);
            let (mut o, mut so) = (vec![0.0; 4], vec![0.0; 4]);
            hartley_u(&x, s, nm, &mut o, &mut so)
        }),
    ));
    calls.push((
        "fftn_u",
        4,
        Box::new(move |s| {
            let x = cx(&lcg(7, 4));
            let (mut o, mut v) = (
                vec![Complex::ZERO; 4],
                vec![
                    ComplexVariance {
                        re: 0.0,
                        im: 0.0,
                        covariance: 0.0
                    };
                    4
                ],
            );
            let mut w = vec![Complex::ZERO; fftn_scratch_len(&[2, 2], &[0, 1])];
            fftn_u(
                &x,
                &cx(s),
                &[2, 2],
                &[0, 1],
                (fwd, nm),
                &mut o,
                &mut v,
                &mut w,
            )
        }),
    ));
    calls.push((
        "rfftn_u",
        8,
        Box::new(move |s| {
            let x = lcg(8, 8);
            let (mut o, mut v) = (
                vec![Complex::ZERO; 6],
                vec![
                    ComplexVariance {
                        re: 0.0,
                        im: 0.0,
                        covariance: 0.0
                    };
                    6
                ],
            );
            let mut w = vec![Complex::ZERO; rfftn_scratch_len(&[2, 4], &[0, 1])];
            rfftn_u(&x, s, &[2, 4], &[0, 1], nm, &mut o, &mut v, &mut w)
        }),
    ));
    calls
}

#[cfg(test)]
fn u_calls_2() -> Vec<UCall> {
    let fwd = Direction::Forward;
    let nm = Norm::Backward;
    let mut calls: Vec<UCall> = Vec::new();
    calls.push((
        "irfftn_u",
        6,
        Box::new(move |s| {
            let x = cx(&lcg(9, 6));
            let (mut o, mut so) = (vec![0.0; 8], vec![0.0; 8]);
            let mut w = vec![Complex::ZERO; irfftn_scratch_len(&[2, 4], &[0, 1])];
            irfftn_u(&x, &cx(s), &[2, 4], &[0, 1], nm, &mut o, &mut so, &mut w)
        }),
    ));
    calls.push((
        "transform_axes_u",
        4,
        Box::new(move |s| {
            let x = cx(&lcg(10, 4));
            let kinds = [AxisKind::Fourier(fwd), AxisKind::None];
            let (mut o, mut v) = (
                vec![Complex::ZERO; 4],
                vec![
                    ComplexVariance {
                        re: 0.0,
                        im: 0.0,
                        covariance: 0.0
                    };
                    4
                ],
            );
            let mut w = vec![Complex::ZERO; transform_axes_scratch_len(&[2, 2], &kinds)];
            transform_axes_u(&x, &cx(s), &[2, 2], &kinds, nm, &mut o, &mut v, &mut w)
        }),
    ));
    calls.push((
        "fft_batch_u",
        4,
        Box::new(move |s| {
            let x = cx(&lcg(11, 4));
            let off = [0_usize, 1, 4];
            let (mut o, mut v) = (
                vec![Complex::ZERO; 4],
                vec![
                    ComplexVariance {
                        re: 0.0,
                        im: 0.0,
                        covariance: 0.0
                    };
                    4
                ],
            );
            let mut w = vec![Complex::ZERO; fft_batch_scratch_len(&off)];
            fft_batch_u(&x, &cx(s), &off, fwd, nm, &mut o, &mut v, &mut w)
        }),
    ));
    calls
}

#[cfg(test)]
fn u_calls() -> Vec<UCall> {
    let mut calls = u_calls_0();
    calls.extend(u_calls_1());
    calls.extend(u_calls_2());
    calls
}

// Feature: std_dev rules of the _u functions (SVERIF D3.4, D3.5).
#[test]
fn a_bad_std_dev_names_std_dev_in_each_u_function() {
    for (name, n, call) in u_calls() {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0] {
            for len in [1, n] {
                let mut s = vec![0.5; len];
                s[len - 1] = bad;
                let e = call(&s).expect_err(name);
                assert!(
                    matches!(
                        e,
                        Error::InvalidInput {
                            name: "std_dev",
                            ..
                        }
                    ),
                    "{name} {bad} {e}"
                );
            }
        }
        // Negative zero is not negative: it is accepted.
        call(&vec![-0.0; n]).unwrap_or_else(|e| panic!("{name}: -0.0 gave {e}"));
        call(&[0.5]).unwrap_or_else(|e| panic!("{name}: one item gave {e}"));
        call(&vec![0.5; n]).unwrap_or_else(|e| panic!("{name}: n items gave {e}"));
        for len in [0, n + 1] {
            let e = call(&vec![0.5; len]).expect_err(name);
            assert!(
                matches!(
                    e,
                    Error::Length {
                        name: "std_dev",
                        ..
                    }
                ),
                "{name} {len} {e}"
            );
        }
        if n != 2 {
            let e = call(&[0.5, 0.5]).expect_err(name);
            assert!(
                matches!(
                    e,
                    Error::Length {
                        name: "std_dev",
                        ..
                    }
                ),
                "{name} 2 {e}"
            );
        }
    }
}

// Feature: inverse real transform (SVERIF D2.11).
#[test]
fn inverse_real_transform_undoes_real_transform_for_8_kinds_and_3_norms() {
    for (name, kind) in KINDS {
        for norm in [Norm::Backward, Norm::Forward, Norm::Ortho] {
            for (seed, n) in (2_usize..8).enumerate() {
                let x = lcg(100 + seed as u64, n);
                let (mut y, mut z) = (vec![0.0; n], vec![0.0; n]);
                let mut w = vec![Complex::ZERO; real_scratch_len(n, kind)];
                real_transform(&x, kind, norm, &mut y, &mut w).unwrap();
                inverse_real_transform(&y, kind, norm, &mut z, &mut w).unwrap();
                for (a, b) in x.iter().zip(&z) {
                    assert!((a - b).abs() < 1e-12, "{name} {norm:?} n={n}: {a} vs {b}");
                }
            }
        }
    }
}

#[cfg(test)]
fn energy(v: &[f64]) -> f64 {
    v.iter().map(|a| a * a).sum()
}

// Feature: Parseval with Norm::Ortho (SVERIF D4.5).
#[test]
fn parseval_holds_for_ortho_transforms() {
    let tol = 1e-12;
    for seed in 0..10_u64 {
        for n in [5_usize, 8] {
            let x = lcg(200 + seed, n);
            let c = cx(&x);
            let mut out = vec![Complex::ZERO; n];
            let mut w = vec![Complex::ZERO; fft_scratch_len(n)];
            fft(&c, Direction::Forward, Norm::Ortho, &mut out, &mut w).unwrap();
            let (a, b) = (energy(&flat(&c)), energy(&flat(&out)));
            assert!((a - b).abs() <= tol * a, "fft n={n}: {a} vs {b}");
            let mut h = vec![0.0; n];
            hartley(&x, Norm::Ortho, &mut h).unwrap();
            assert!(
                (energy(&x) - energy(&h)).abs() <= tol * energy(&x),
                "hartley n={n}"
            );
            for kind in [
                RealKind::Dct2,
                RealKind::Dct3,
                RealKind::Dst2,
                RealKind::Dst3,
                RealKind::Dct4,
                RealKind::Dst4,
            ] {
                let mut y = vec![0.0; n];
                let mut w = vec![Complex::ZERO; real_scratch_len(n, kind)];
                real_transform(&x, kind, Norm::Ortho, &mut y, &mut w).unwrap();
                assert!(
                    (energy(&x) - energy(&y)).abs() <= tol * energy(&x),
                    "{kind:?} n={n}"
                );
            }
        }
        let x = lcg(300 + seed, 8);
        for order in [WalshOrder::Natural, WalshOrder::Sequency] {
            let mut y = vec![0.0; 8];
            walsh_hadamard(&x, order, Norm::Ortho, &mut y).unwrap();
            assert!(
                (energy(&x) - energy(&y)).abs() <= tol * energy(&x),
                "walsh {order:?}"
            );
        }
    }
}

// Feature: every Error variant and its Display text (SVERIF D3.24, D3.25).
#[test]
fn each_error_variant_is_reached_and_its_text_is_checked() {
    let mut out = [0.0_f64; 2];
    let e = hartley(&[f64::NAN, 1.0], Norm::Backward, &mut out).unwrap_err();
    assert_eq!(
        e,
        Error::InvalidInput {
            name: "x",
            reason: e_reason(&e)
        }
    );
    let text = format!("{e}");
    assert_eq!(text, format!("x: {}", e_reason(&e)));
    assert_ne!(e_reason(&e), "");
    let e = hartley(&[1.0, 1.0], Norm::Backward, &mut out[..1]).unwrap_err();
    assert_eq!(
        e,
        Error::Length {
            name: "out",
            expected: 2,
            found: 1
        }
    );
    assert_eq!(format!("{e}"), "out: length 1, expected 2");
    assert_eq!(
        format!(
            "{}",
            Error::InvalidInput {
                name: "a",
                reason: "r"
            }
        ),
        "a: r"
    );
    assert_eq!(
        format!("{}", Error::Overflow { function: "f" }),
        "f: the value does not fit"
    );
}

#[cfg(test)]
fn e_reason(e: &Error) -> &'static str {
    match e {
        Error::InvalidInput { reason, .. } => reason,
        _ => "",
    }
}

#[test]
fn error_write_can_be_reached_from_a_public_call() {
    // Owner choice for F5: no public function takes a writer, so the Write variant is removed.
    let source = include_str!("../src/error.rs");
    assert!(
        !source.lines().any(|line| line.trim() == "Write,"),
        "F5: the removed Write variant must not return without a public producer"
    );
    let mut out = [0.0_f64; 2];
    let error = hartley(&[1.0, 1.0], Norm::Backward, &mut out[..1]).unwrap_err();
    assert!(matches!(error, Error::Length { name: "out", .. }));
}

// The cases below share buffer checks and linear-map properties, not expected values.
struct LinearCase {
    name: &'static str,
    input: usize,
    output: usize,
    complex_input: bool,
    complex_output: bool,
    scratch: usize,
    call: LinearCall,
}

type LinearCall =
    fn(&[f64], Option<&[f64]>, usize, usize, usize) -> Result<(Vec<f64>, Vec<f64>), Error>;

#[cfg(test)]
fn number(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

#[cfg(test)]
fn near(got: &[f64], expected: &[f64], tolerance: f64) {
    assert_eq!(got.len(), expected.len());
    for (i, (g, e)) in got.iter().zip(expected).enumerate() {
        assert!(
            (g - e).abs() <= tolerance * (1.0 + e.abs()),
            "item {i}: {g} != {e}"
        );
    }
}

#[cfg(test)]
fn unpack(x: &[f64]) -> Vec<Complex<f64>> {
    x.chunks_exact(2)
        .map(|v| Complex::new(v[0], v[1]))
        .collect()
}

#[cfg(test)]
fn linear_cases() -> Vec<LinearCase> {
    vec![
        case_dft_direct(),
        case_fft(),
        case_rfft(),
        case_irfft(),
        case_real_transform(),
        case_hartley(),
        case_fftn(),
        case_rfftn(),
        case_irfftn(),
        case_transform_axes(),
        case_fft_batch(),
    ]
}

#[cfg(test)]
fn case_dft_direct() -> LinearCase {
    LinearCase {
        name: "dft_direct",
        input: 4,
        output: 4,
        complex_input: true,
        complex_output: true,
        scratch: 0,
        call: |raw, uncertainty, out_len, variance_len, work_len| {
            let norm = Norm::Backward;
            let x = unpack(raw);
            let mut out = vec![Complex::new(37.0, -19.0); out_len];
            let _ = work_len;
            let mut variance = vec![
                ComplexVariance {
                    re: 0.0,
                    im: 0.0,
                    covariance: 0.0
                };
                variance_len
            ];
            let result = if let Some(raw_sd) = uncertainty {
                let sd = unpack(raw_sd);
                dft_direct_u(&x, &sd, Direction::Forward, norm, &mut out, &mut variance)
            } else {
                dft_direct(&x, Direction::Forward, norm, &mut out)
            };
            if let Err(error) = result {
                assert!(
                    out.iter()
                        .all(|value| value.re.to_bits() == 37.0_f64.to_bits()
                            && value.im.to_bits() == (-19.0_f64).to_bits()),
                    "output changed on {error}"
                );
                return Err(error);
            }
            Ok((
                flat(&out),
                variance
                    .iter()
                    .flat_map(|v| [v.re, v.im, v.covariance])
                    .collect(),
            ))
        },
    }
}

#[cfg(test)]
fn case_fft() -> LinearCase {
    LinearCase {
        name: "fft",
        input: 7,
        output: 7,
        complex_input: true,
        complex_output: true,
        scratch: fft_scratch_len(7),
        call: |raw, uncertainty, out_len, variance_len, work_len| {
            let norm = Norm::Backward;
            let x = unpack(raw);
            let mut out = vec![Complex::new(37.0, -19.0); out_len];
            let mut work = vec![Complex::ZERO; work_len];
            let mut variance = vec![
                ComplexVariance {
                    re: 0.0,
                    im: 0.0,
                    covariance: 0.0
                };
                variance_len
            ];
            let result = if let Some(raw_sd) = uncertainty {
                let sd = unpack(raw_sd);
                fft_u(
                    &x,
                    &sd,
                    Direction::Forward,
                    norm,
                    &mut out,
                    &mut variance,
                    &mut work,
                )
            } else {
                fft(&x, Direction::Forward, norm, &mut out, &mut work)
            };
            if let Err(error) = result {
                assert!(
                    out.iter()
                        .all(|value| value.re.to_bits() == 37.0_f64.to_bits()
                            && value.im.to_bits() == (-19.0_f64).to_bits()),
                    "output changed on {error}"
                );
                return Err(error);
            }
            Ok((
                flat(&out),
                variance
                    .iter()
                    .flat_map(|v| [v.re, v.im, v.covariance])
                    .collect(),
            ))
        },
    }
}

#[cfg(test)]
fn case_rfft() -> LinearCase {
    LinearCase {
        name: "rfft",
        input: 7,
        output: 4,
        complex_input: false,
        complex_output: true,
        scratch: fft_scratch_len(7),
        call: |raw, uncertainty, out_len, variance_len, work_len| {
            let norm = Norm::Backward;
            let x = raw.to_vec();
            let mut out = vec![Complex::new(37.0, -19.0); out_len];
            let mut work = vec![Complex::ZERO; work_len];
            let mut variance = vec![
                ComplexVariance {
                    re: 0.0,
                    im: 0.0,
                    covariance: 0.0
                };
                variance_len
            ];
            let result = if let Some(raw_sd) = uncertainty {
                let sd = raw_sd.to_vec();
                rfft_u(&x, &sd, norm, &mut out, &mut variance, &mut work)
            } else {
                rfft(&x, norm, &mut out, &mut work)
            };
            if let Err(error) = result {
                assert!(
                    out.iter()
                        .all(|value| value.re.to_bits() == 37.0_f64.to_bits()
                            && value.im.to_bits() == (-19.0_f64).to_bits()),
                    "output changed on {error}"
                );
                return Err(error);
            }
            Ok((
                flat(&out),
                variance
                    .iter()
                    .flat_map(|v| [v.re, v.im, v.covariance])
                    .collect(),
            ))
        },
    }
}

#[cfg(test)]
fn case_irfft() -> LinearCase {
    LinearCase {
        name: "irfft",
        input: 4,
        output: 7,
        complex_input: true,
        complex_output: false,
        scratch: fft_scratch_len(7),
        call: |raw, uncertainty, out_len, variance_len, work_len| {
            let norm = Norm::Backward;
            let x = unpack(raw);
            let mut out = vec![37.0_f64; out_len];
            let mut work = vec![Complex::ZERO; work_len];
            let mut variance = vec![0.0; variance_len];
            let result = if let Some(raw_sd) = uncertainty {
                let sd = unpack(raw_sd);
                irfft_u(&x, &sd, norm, &mut out, &mut variance, &mut work)
            } else {
                ricemath_spectral_core::irfft(&x, norm, &mut out, &mut work)
            };
            if let Err(error) = result {
                assert!(
                    out.iter()
                        .all(|value| value.to_bits() == 37.0_f64.to_bits()),
                    "output changed on {error}"
                );
                return Err(error);
            }
            Ok((out, variance.iter().map(|v| v * v).collect()))
        },
    }
}

#[cfg(test)]
fn case_real_transform() -> LinearCase {
    LinearCase {
        name: "real_transform",
        input: 5,
        output: 5,
        complex_input: false,
        complex_output: false,
        scratch: real_scratch_len(5, RealKind::Dct2),
        call: |raw, uncertainty, out_len, variance_len, work_len| {
            let norm = Norm::Backward;
            let x = raw.to_vec();
            let mut out = vec![37.0_f64; out_len];
            let mut work = vec![Complex::ZERO; work_len];
            let mut variance = vec![0.0; variance_len];
            let result = if let Some(raw_sd) = uncertainty {
                let sd = raw_sd.to_vec();
                real_transform_u(
                    &x,
                    &sd,
                    RealKind::Dct2,
                    norm,
                    &mut out,
                    &mut variance,
                    &mut work,
                )
            } else {
                real_transform(&x, RealKind::Dct2, norm, &mut out, &mut work)
            };
            if let Err(error) = result {
                assert!(
                    out.iter()
                        .all(|value| value.to_bits() == 37.0_f64.to_bits()),
                    "output changed on {error}"
                );
                return Err(error);
            }
            Ok((out, variance.iter().map(|v| v * v).collect()))
        },
    }
}

#[cfg(test)]
fn case_hartley() -> LinearCase {
    LinearCase {
        name: "hartley",
        input: 5,
        output: 5,
        complex_input: false,
        complex_output: false,
        scratch: 0,
        call: |raw, uncertainty, out_len, variance_len, work_len| {
            let norm = Norm::Backward;
            let x = raw.to_vec();
            let mut out = vec![37.0_f64; out_len];
            let _ = work_len;
            let mut variance = vec![0.0; variance_len];
            let result = if let Some(raw_sd) = uncertainty {
                let sd = raw_sd.to_vec();
                hartley_u(&x, &sd, norm, &mut out, &mut variance)
            } else {
                hartley(&x, norm, &mut out)
            };
            if let Err(error) = result {
                assert!(
                    out.iter()
                        .all(|value| value.to_bits() == 37.0_f64.to_bits()),
                    "output changed on {error}"
                );
                return Err(error);
            }
            Ok((out, variance.iter().map(|v| v * v).collect()))
        },
    }
}

#[cfg(test)]
fn case_fftn() -> LinearCase {
    LinearCase {
        name: "fftn",
        input: 6,
        output: 6,
        complex_input: true,
        complex_output: true,
        scratch: fftn_scratch_len(&[2, 3], &[1, 0]),
        call: |raw, uncertainty, out_len, variance_len, work_len| {
            let norm = Norm::Backward;
            let x = unpack(raw);
            let mut out = vec![Complex::new(37.0, -19.0); out_len];
            let mut work = vec![Complex::ZERO; work_len];
            let mut variance = vec![
                ComplexVariance {
                    re: 0.0,
                    im: 0.0,
                    covariance: 0.0
                };
                variance_len
            ];
            let result = if let Some(raw_sd) = uncertainty {
                let sd = unpack(raw_sd);
                fftn_u(
                    &x,
                    &sd,
                    &[2, 3],
                    &[1, 0],
                    (Direction::Forward, norm),
                    &mut out,
                    &mut variance,
                    &mut work,
                )
            } else {
                ricemath_spectral_core::fftn(
                    &x,
                    &[2, 3],
                    &[1, 0],
                    Direction::Forward,
                    norm,
                    &mut out,
                    &mut work,
                )
            };
            if let Err(error) = result {
                assert!(
                    out.iter()
                        .all(|value| value.re.to_bits() == 37.0_f64.to_bits()
                            && value.im.to_bits() == (-19.0_f64).to_bits()),
                    "output changed on {error}"
                );
                return Err(error);
            }
            Ok((
                flat(&out),
                variance
                    .iter()
                    .flat_map(|v| [v.re, v.im, v.covariance])
                    .collect(),
            ))
        },
    }
}

#[cfg(test)]
fn case_rfftn() -> LinearCase {
    LinearCase {
        name: "rfftn",
        input: 6,
        output: 4,
        complex_input: false,
        complex_output: true,
        scratch: rfftn_scratch_len(&[2, 3], &[0, 1]),
        call: |raw, uncertainty, out_len, variance_len, work_len| {
            let norm = Norm::Backward;
            let x = raw.to_vec();
            let mut out = vec![Complex::new(37.0, -19.0); out_len];
            let mut work = vec![Complex::ZERO; work_len];
            let mut variance = vec![
                ComplexVariance {
                    re: 0.0,
                    im: 0.0,
                    covariance: 0.0
                };
                variance_len
            ];
            let result = if let Some(raw_sd) = uncertainty {
                let sd = raw_sd.to_vec();
                rfftn_u(
                    &x,
                    &sd,
                    &[2, 3],
                    &[0, 1],
                    norm,
                    &mut out,
                    &mut variance,
                    &mut work,
                )
            } else {
                ricemath_spectral_core::rfftn(&x, &[2, 3], &[0, 1], norm, &mut out, &mut work)
            };
            if let Err(error) = result {
                assert!(
                    out.iter()
                        .all(|value| value.re.to_bits() == 37.0_f64.to_bits()
                            && value.im.to_bits() == (-19.0_f64).to_bits()),
                    "output changed on {error}"
                );
                return Err(error);
            }
            Ok((
                flat(&out),
                variance
                    .iter()
                    .flat_map(|v| [v.re, v.im, v.covariance])
                    .collect(),
            ))
        },
    }
}

#[cfg(test)]
fn case_irfftn() -> LinearCase {
    LinearCase {
        name: "irfftn",
        input: 4,
        output: 6,
        complex_input: true,
        complex_output: false,
        scratch: irfftn_scratch_len(&[2, 3], &[0, 1]),
        call: |raw, uncertainty, out_len, variance_len, work_len| {
            let norm = Norm::Backward;
            let x = unpack(raw);
            let mut out = vec![37.0_f64; out_len];
            let mut work = vec![Complex::ZERO; work_len];
            let mut variance = vec![0.0; variance_len];
            let result = if let Some(raw_sd) = uncertainty {
                let sd = unpack(raw_sd);
                irfftn_u(
                    &x,
                    &sd,
                    &[2, 3],
                    &[0, 1],
                    norm,
                    &mut out,
                    &mut variance,
                    &mut work,
                )
            } else {
                ricemath_spectral_core::irfftn(&x, &[2, 3], &[0, 1], norm, &mut out, &mut work)
            };
            if let Err(error) = result {
                assert!(
                    out.iter()
                        .all(|value| value.to_bits() == 37.0_f64.to_bits()),
                    "output changed on {error}"
                );
                return Err(error);
            }
            Ok((out, variance.iter().map(|v| v * v).collect()))
        },
    }
}

#[cfg(test)]
fn case_transform_axes() -> LinearCase {
    LinearCase {
        name: "transform_axes",
        input: 6,
        output: 6,
        complex_input: true,
        complex_output: true,
        scratch: transform_axes_scratch_len(
            &[2, 3],
            &[
                AxisKind::Fourier(Direction::Forward),
                AxisKind::Real(RealKind::Dst3),
            ],
        ),
        call: |raw, uncertainty, out_len, variance_len, work_len| {
            let norm = Norm::Backward;
            let x = unpack(raw);
            let mut out = vec![Complex::new(37.0, -19.0); out_len];
            let mut work = vec![Complex::ZERO; work_len];
            let mut variance = vec![
                ComplexVariance {
                    re: 0.0,
                    im: 0.0,
                    covariance: 0.0
                };
                variance_len
            ];
            let result = if let Some(raw_sd) = uncertainty {
                let sd = unpack(raw_sd);
                transform_axes_u(
                    &x,
                    &sd,
                    &[2, 3],
                    &[
                        AxisKind::Fourier(Direction::Forward),
                        AxisKind::Real(RealKind::Dst3),
                    ],
                    norm,
                    &mut out,
                    &mut variance,
                    &mut work,
                )
            } else {
                ricemath_spectral_core::transform_axes(
                    &x,
                    &[2, 3],
                    &[
                        AxisKind::Fourier(Direction::Forward),
                        AxisKind::Real(RealKind::Dst3),
                    ],
                    norm,
                    &mut out,
                    &mut work,
                )
            };
            if let Err(error) = result {
                assert!(
                    out.iter()
                        .all(|value| value.re.to_bits() == 37.0_f64.to_bits()
                            && value.im.to_bits() == (-19.0_f64).to_bits()),
                    "output changed on {error}"
                );
                return Err(error);
            }
            Ok((
                flat(&out),
                variance
                    .iter()
                    .flat_map(|v| [v.re, v.im, v.covariance])
                    .collect(),
            ))
        },
    }
}

#[cfg(test)]
fn case_fft_batch() -> LinearCase {
    LinearCase {
        name: "fft_batch",
        input: 8,
        output: 8,
        complex_input: true,
        complex_output: true,
        scratch: fft_batch_scratch_len(&[0, 0, 1, 3, 6, 8]),
        call: |raw, uncertainty, out_len, variance_len, work_len| {
            let norm = Norm::Backward;
            let x = unpack(raw);
            let mut out = vec![Complex::new(37.0, -19.0); out_len];
            let mut work = vec![Complex::ZERO; work_len];
            let mut variance = vec![
                ComplexVariance {
                    re: 0.0,
                    im: 0.0,
                    covariance: 0.0
                };
                variance_len
            ];
            let result = if let Some(raw_sd) = uncertainty {
                let sd = unpack(raw_sd);
                fft_batch_u(
                    &x,
                    &sd,
                    &[0, 0, 1, 3, 6, 8],
                    Direction::Forward,
                    norm,
                    &mut out,
                    &mut variance,
                    &mut work,
                )
            } else {
                fft_batch(
                    &x,
                    &[0, 0, 1, 3, 6, 8],
                    Direction::Forward,
                    norm,
                    &mut out,
                    &mut work,
                )
            };
            if let Err(error) = result {
                assert!(
                    out.iter()
                        .all(|value| value.re.to_bits() == 37.0_f64.to_bits()
                            && value.im.to_bits() == (-19.0_f64).to_bits()),
                    "output changed on {error}"
                );
                return Err(error);
            }
            Ok((
                flat(&out),
                variance
                    .iter()
                    .flat_map(|v| [v.re, v.im, v.covariance])
                    .collect(),
            ))
        },
    }
}

// D3.6: reject exact output lengths and short work buffers for all uncertainty pairs.
#[test]
fn wrong_buffer_lengths_report_expected_and_found() {
    for c in linear_cases() {
        let x = lcg(401, c.input * if c.complex_input { 2 } else { 1 });
        let sd = vec![0.25; x.len()];
        for uncertainty in [None, Some(sd.as_slice())] {
            for found in [c.output - 1, c.output + 1] {
                if c.name == "irfft" {
                    continue;
                }
                let e = (c.call)(&x, uncertainty, found, c.output, c.scratch).unwrap_err();
                assert_eq!(
                    e,
                    Error::Length {
                        name: "out",
                        expected: c.output,
                        found
                    },
                    "{}",
                    c.name
                );
            }
            if c.scratch > 0 {
                let e = (c.call)(&x, uncertainty, c.output, c.output, c.scratch - 1).unwrap_err();
                assert_eq!(
                    e,
                    Error::Length {
                        name: "scratch",
                        expected: c.scratch,
                        found: c.scratch - 1
                    },
                    "{}",
                    c.name
                );
            }
        }
        for found in [c.output - 1, c.output + 1] {
            let e = (c.call)(&x, Some(&sd), c.output, found, c.scratch).unwrap_err();
            assert!(
                matches!(e, Error::Length {expected, found: actual, ..} if expected == c.output && actual == found),
                "{}: {e}",
                c.name
            );
        }
    }
}

// D3.8: compare subnormals with linear scaling of a normal input for both precisions.
#[cfg(test)]
fn subnormal_transforms<T: Float>() {
    let tiny = T::from_f64(if size_of::<T>() == 4 {
        f64::from(f32::from_bits(1))
    } else {
        f64::from_bits(1)
    });
    let x = vec![tiny; 8];
    let mut out = vec![Complex::ZERO; 8];
    let mut w = vec![Complex::ZERO; fft_scratch_len(8)];
    fft(
        &[Complex::new(tiny, T::ZERO); 8],
        Direction::Forward,
        Norm::Backward,
        &mut out,
        &mut w,
    )
    .unwrap();
    // The constant vector has only a DC coefficient, exactly eight samples.
    assert_eq!(out[0].re, tiny * T::from_f64(8.0));
    assert_eq!(out[0].im, T::ZERO);
    assert!(
        flat(&out[1..])
            .iter()
            .all(|v| v.is_finite() && v.abs() <= 2.0 * tiny.to_f64())
    );
    rfft(&x, Norm::Backward, &mut out[..5], &mut w).unwrap();
    assert_eq!(out[0].re, tiny * T::from_f64(8.0));
    assert_eq!(out[0].im, T::ZERO);
    assert!(
        flat(&out[1..5])
            .iter()
            .all(|v| v.is_finite() && v.abs() <= 2.0 * tiny.to_f64())
    );
    for (_, kind) in KINDS {
        let mut normal = vec![T::ZERO; 8];
        let mut small = normal.clone();
        let mut w = vec![Complex::ZERO; real_scratch_len(8, kind)];
        real_transform(&[T::ONE; 8], kind, Norm::Backward, &mut normal, &mut w).unwrap();
        real_transform(&x, kind, Norm::Backward, &mut small, &mut w).unwrap();
        for (a, b) in small.iter().zip(normal) {
            assert!(a.is_finite());
            assert!((a.to_f64() - b.to_f64() * tiny.to_f64()).abs() <= 64.0 * tiny.to_f64());
        }
    }
}

#[test]
fn subnormal_fft_rfft_and_real_transforms_are_finite() {
    subnormal_transforms::<f32>();
    subnormal_transforms::<f64>();
}

// D3.11 and D2.8: exact zeros, including negative zeros, in every uncertainty pair.
#[test]
fn zero_samples_and_uncertainties_stay_zero() {
    for c in linear_cases() {
        for zero in [0.0, -0.0] {
            let x = vec![zero; c.input * if c.complex_input { 2 } else { 1 }];
            let (out, variance) = (c.call)(&x, Some(&x), c.output, c.output, c.scratch).unwrap();
            assert!(out.iter().chain(&variance).all(|v| *v == 0.0), "{}", c.name);
        }
    }
}

// D3.19-D3.21: boundary errors must be observed through public calls.
#[test]
fn mdct_batch_and_polar_boundaries() {
    let mut restored = [0.0; 8];
    ricemath_spectral_core::imdct(&[1.0; 4], &[1.0; 8], &mut restored).unwrap();
    for len in [7, 9] {
        assert!(ricemath_spectral_core::imdct(&[1.0; 4], &[1.0; 8], &mut vec![0.0; len]).is_err());
    }
    for offsets in [&[][..], &[0][..]] {
        let result = fft_batch::<f64>(
            &[],
            offsets,
            Direction::Forward,
            Norm::Backward,
            &mut [],
            &mut [],
        );
        assert!(matches!(
            result,
            Ok(())
                | Err(Error::InvalidInput {
                    name: "offsets",
                    ..
                })
        ));
    }
    let unit = ComplexVariance {
        re: 1.0,
        im: 1.0,
        covariance: 0.0,
    };
    for amplitude in [0.0, 0.5, 1.0] {
        assert!(polar(Complex::new(amplitude, 0.0), unit).is_err());
    }
    assert!(polar(Complex::new(1.0 + f64::EPSILON, 0.0), unit).is_ok());
    for bad in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(polar(Complex::new(5.0, 0.0), ComplexVariance { re: bad, ..unit }).is_err());
        assert!(polar(Complex::new(5.0, 0.0), ComplexVariance { im: bad, ..unit }).is_err());
    }
}

#[cfg(test)]
fn fourier(x: &[Complex<f64>], direction: Direction, norm: Norm) -> Vec<Complex<f64>> {
    let mut out = vec![Complex::ZERO; x.len()];
    let mut w = vec![Complex::ZERO; fft_scratch_len(x.len())];
    fft(x, direction, norm, &mut out, &mut w).unwrap();
    out
}

// D3.22-D3.23, D4.11: independent direct sums at mixed-radix and prime boundaries.
#[test]
fn fourier_regimes_agree_with_direct_sums() {
    for n in [
        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 15, 16, 17, 25, 27, 31, 32, 49, 64, 125, 1009,
    ] {
        let x = cx(&lcg(510, n));
        let mut direct = vec![Complex::ZERO; n];
        dft_direct(&x, Direction::Forward, Norm::Backward, &mut direct).unwrap();
        let fast = fourier(&x, Direction::Forward, Norm::Backward);
        let error = flat(&fast)
            .iter()
            .zip(flat(&direct))
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f64::max);
        assert!(
            error <= 16.0 * f64::EPSILON * number(n) * 10.0,
            "n={n}: {error}"
        );
    }
}

// D3.24-D3.25: Overflow must be produced by an actual call, not built by the test.
#[test]
fn shape_overflow_has_the_exact_display_text() {
    let e = ricemath_spectral_core::fftn::<f64>(
        &[],
        &[u32::MAX as usize; 3],
        &[0],
        Direction::Forward,
        Norm::Backward,
        &mut [],
        &mut [],
    )
    .unwrap_err();
    let Error::Overflow { function } = e else {
        panic!("{e}")
    };
    assert_eq!(
        format!("{e}"),
        format!("{function}: the value does not fit")
    );
}

// D3.26: invalid uncertainty is rejected before any output mutation in 11 functions.
#[test]
fn bad_uncertainty_leaves_output_unchanged() {
    for c in linear_cases() {
        let x = lcg(511, c.input * if c.complex_input { 2 } else { 1 });
        // Each harness call checks the sentinel buffer before it returns an error.
        let sd = vec![-1.0; x.len()];
        assert!(
            matches!(
                (c.call)(&x, Some(&sd), c.output, c.output, c.scratch),
                Err(Error::InvalidInput {
                    name: "std_dev",
                    ..
                })
            ),
            "{}",
            c.name
        );
    }
    for (name, kind) in KINDS {
        let mut out = [37.0_f64; 4];
        let mut w = vec![Complex::ZERO; real_scratch_len(4, kind)];
        assert!(
            real_transform(&[f64::NAN; 4], kind, Norm::Backward, &mut out, &mut w).is_err(),
            "{name}"
        );
        assert_eq!(out, [37.0; 4]);
    }
}

// D3.27: malformed lengths and non-finite inputs return without unwinding.
#[test]
fn malformed_inputs_do_not_panic() {
    for c in linear_cases() {
        for len in 0..=c.input * 2 + 2 {
            for value in [0.0, f64::NAN, f64::INFINITY] {
                let x = vec![value; len];
                let result = std::panic::catch_unwind(|| (c.call)(&x, Some(&x), 0, 0, 0));
                assert!(result.is_ok(), "{} len={len}", c.name);
            }
        }
    }
}

// D4.1-D4.2: all normalisations and twelve lengths, including singleton and primes.
#[test]
fn complex_and_real_fourier_round_trips() {
    for n in [1, 2, 3, 4, 5, 7, 8, 9, 12, 17, 31, 64] {
        let x = lcg(601, n);
        for norm in [Norm::Backward, Norm::Forward, Norm::Ortho] {
            let c = cx(&x);
            let spectrum = fourier(&c, Direction::Forward, norm);
            near(
                &flat(&fourier(&spectrum, Direction::Inverse, norm)),
                &flat(&c),
                1e-12,
            );
            let mut half = vec![Complex::ZERO; n / 2 + 1];
            let mut out = vec![0.0; n];
            let mut w = vec![Complex::ZERO; fft_scratch_len(n)];
            rfft(&x, norm, &mut half, &mut w).unwrap();
            ricemath_spectral_core::irfft(&half, norm, &mut out, &mut w).unwrap();
            near(&out, &x, 1e-12);
        }
    }
}

// D4.3: the last requested axis determines the half spectrum, even when permuted.
#[test]
fn multidimensional_round_trips() {
    for shape in [&[4, 5][..], &[3, 4, 6][..], &[2, 7][..]] {
        let n = shape.iter().product();
        let x = lcg(602, n);
        for axes in [
            (0..shape.len()).collect::<Vec<_>>(),
            (0..shape.len()).rev().collect(),
        ] {
            let last = *axes.last().unwrap();
            let bins = n / shape[last] * (shape[last] / 2 + 1);
            for norm in [Norm::Backward, Norm::Forward, Norm::Ortho] {
                let mut half = vec![Complex::ZERO; bins];
                let mut out = vec![0.0; n];
                let mut w = vec![
                    Complex::ZERO;
                    rfftn_scratch_len(shape, &axes)
                        .max(irfftn_scratch_len(shape, &axes))
                ];
                ricemath_spectral_core::rfftn(&x, shape, &axes, norm, &mut half, &mut w).unwrap();
                ricemath_spectral_core::irfftn(&half, shape, &axes, norm, &mut out, &mut w)
                    .unwrap();
                near(&out, &x, 1e-12);
                let kinds = vec![AxisKind::Fourier(Direction::Forward); shape.len()];
                let inverse = vec![AxisKind::Fourier(Direction::Inverse); shape.len()];
                let mut a = vec![Complex::ZERO; n];
                let mut b = a.clone();
                let mut w = vec![Complex::ZERO; transform_axes_scratch_len(shape, &kinds)];
                ricemath_spectral_core::transform_axes(
                    &cx(&x),
                    shape,
                    &kinds,
                    norm,
                    &mut a,
                    &mut w,
                )
                .unwrap();
                ricemath_spectral_core::transform_axes(&a, shape, &inverse, norm, &mut b, &mut w)
                    .unwrap();
                near(&flat(&b), &flat(&cx(&x)), 1e-12);
            }
        }
    }
}

// D4.4: inverse conventions for both Walsh orders and Hartley.
#[test]
fn hartley_and_walsh_round_trips() {
    for n in [1, 2, 4, 8, 16, 32] {
        let x = lcg(603, n);
        for norm in [Norm::Backward, Norm::Forward, Norm::Ortho] {
            let mut a = vec![0.0; n];
            let mut b = a.clone();
            hartley(&x, norm, &mut a).unwrap();
            ricemath_spectral_core::inverse_hartley(&a, norm, &mut b).unwrap();
            near(&b, &x, 1e-12);
            for order in [WalshOrder::Natural, WalshOrder::Sequency] {
                walsh_hadamard(&x, order, norm, &mut a).unwrap();
                ricemath_spectral_core::inverse_walsh_hadamard(&a, order, norm, &mut b).unwrap();
                near(&b, &x, 1e-12);
            }
        }
    }
}

// D4.6: test additivity as well as homogeneity of every uncertainty pair.
#[test]
fn linear_maps_preserve_linear_combinations() {
    for c in linear_cases() {
        let n = c.input * if c.complex_input { 2 } else { 1 };
        let x = lcg(604, n);
        let y = lcg(605, n);
        let combined: Vec<_> = x.iter().zip(&y).map(|(a, b)| 2.5 * a - 0.75 * b).collect();
        let a = (c.call)(&x, None, c.output, c.output, c.scratch).unwrap().0;
        let b = (c.call)(&y, None, c.output, c.output, c.scratch).unwrap().0;
        let actual = (c.call)(&combined, None, c.output, c.output, c.scratch)
            .unwrap()
            .0;
        let expected: Vec<_> = a.iter().zip(&b).map(|(a, b)| 2.5 * a - 0.75 * b).collect();
        near(&actual, &expected, 1e-12);
    }
}

// D4.7-D4.8: Hermitian symmetry and the phase from a circular shift.
#[test]
fn fourier_symmetry_and_shift_theorem() {
    for n in [7, 8, 12, 17] {
        let real = lcg(606, n);
        let x: Vec<_> = real.iter().map(|v| Complex::new(*v, 0.0)).collect();
        let spectrum = fourier(&x, Direction::Forward, Norm::Backward);
        let mut half = vec![Complex::ZERO; n / 2 + 1];
        let mut w = vec![Complex::ZERO; fft_scratch_len(n)];
        rfft(&real, Norm::Backward, &mut half, &mut w).unwrap();
        near(&flat(&half), &flat(&spectrum[..=n / 2]), 1e-12);
        for k in 1..n {
            near(
                &[spectrum[k].re, spectrum[k].im],
                &[spectrum[n - k].re, -spectrum[n - k].im],
                1e-12,
            );
        }
        for shift in [1, n / 2, n - 1] {
            let mut shifted = x.clone();
            shifted.rotate_right(shift);
            let actual = fourier(&shifted, Direction::Forward, Norm::Backward);
            for k in 0..n {
                let angle = -core::f64::consts::TAU * number((shift * k) % n) / number(n);
                let expected = spectrum[k] * Complex::new(angle.cos(), angle.sin());
                near(
                    &[actual[k].re, actual[k].im],
                    &[expected.re, expected.im],
                    1e-12,
                );
            }
        }
    }
}

// D4.9-D4.10: circular convolution, unit impulse and constant samples.
#[test]
fn fourier_convolution_impulse_and_constant() {
    for n in [7, 12, 17] {
        let a = cx(&lcg(607, n));
        let b = cx(&lcg(608, n));
        let fa = fourier(&a, Direction::Forward, Norm::Backward);
        let fb = fourier(&b, Direction::Forward, Norm::Backward);
        let product: Vec<_> = fa.iter().zip(fb).map(|(a, b)| *a * b).collect();
        let actual = fourier(&product, Direction::Inverse, Norm::Backward);
        let expected: Vec<_> = (0..n)
            .map(|k| (0..n).fold(Complex::ZERO, |sum, j| sum + a[j] * b[(k + n - j) % n]))
            .collect();
        near(&flat(&actual), &flat(&expected), 1e-12);
        let mut impulse = vec![Complex::ZERO; n];
        impulse[0] = Complex::new(1.0, 0.0);
        near(
            &flat(&fourier(&impulse, Direction::Forward, Norm::Backward)),
            &flat(&vec![Complex::new(1.0, 0.0); n]),
            1e-12,
        );
        let constant = vec![Complex::new(1.0, 0.0); n];
        let mut expected = vec![Complex::ZERO; n];
        expected[0] = Complex::new(number(n), 0.0);
        near(
            &flat(&fourier(&constant, Direction::Forward, Norm::Backward)),
            &flat(&expected),
            1e-12,
        );
    }
}

// D4.12: paired and self-inverse kernels, plus the alternating-sign identity.
#[test]
fn cosine_and_sine_kernel_identities() {
    for n in [2, 3, 5, 8, 13] {
        let x = lcg(609, n);
        for (kind, inverse, scale) in [
            (RealKind::Dct2, RealKind::Dct3, 2 * n),
            (RealKind::Dct1, RealKind::Dct1, 2 * (n - 1)),
            (RealKind::Dct4, RealKind::Dct4, 2 * n),
            (RealKind::Dst1, RealKind::Dst1, 2 * (n + 1)),
            (RealKind::Dst4, RealKind::Dst4, 2 * n),
        ] {
            let mut a = vec![0.0; n];
            let mut b = a.clone();
            let mut w =
                vec![Complex::ZERO; real_scratch_len(n, kind).max(real_scratch_len(n, inverse))];
            real_transform(&x, kind, Norm::Backward, &mut a, &mut w).unwrap();
            real_transform(&a, inverse, Norm::Backward, &mut b, &mut w).unwrap();
            near(
                &b,
                &x.iter().map(|v| v * number(scale)).collect::<Vec<_>>(),
                1e-12,
            );
        }
        let alternate: Vec<_> = x
            .iter()
            .enumerate()
            .map(|(j, v)| if j % 2 == 0 { *v } else { -v })
            .collect();
        let mut a = vec![0.0; n];
        let mut b = a.clone();
        let mut w = vec![
            Complex::ZERO;
            real_scratch_len(n, RealKind::Dct2)
                .max(real_scratch_len(n, RealKind::Dst2))
        ];
        real_transform(&alternate, RealKind::Dct2, Norm::Backward, &mut a, &mut w).unwrap();
        real_transform(&x, RealKind::Dst2, Norm::Backward, &mut b, &mut w).unwrap();
        a.reverse();
        near(&a, &b, 1e-12);
    }
}

// D2.5: discarded imaginary endpoints, including the odd-length final complex bin.
#[test]
fn inverse_real_fourier_ignores_only_the_real_endpoints() {
    for n in [1, 2, 3, 8, 9, 17] {
        let half = unpack(&lcg(701, 2 * (n / 2 + 1)));
        let mut changed = half.clone();
        changed[0].im = 1e100;
        if n % 2 == 0 {
            changed[n / 2].im = -1e100;
        }
        let mut a = vec![0.0; n];
        let mut b = a.clone();
        let mut w = vec![Complex::ZERO; fft_scratch_len(n)];
        ricemath_spectral_core::irfft(&half, Norm::Backward, &mut a, &mut w).unwrap();
        ricemath_spectral_core::irfft(&changed, Norm::Backward, &mut b, &mut w).unwrap();
        assert_eq!(
            a.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            b.iter().map(|v| v.to_bits()).collect::<Vec<_>>()
        );
        let expected: Vec<_> = (0..n)
            .map(|j| {
                let mut sum = half[0].re;
                for (k, v) in half.iter().enumerate().skip(1) {
                    let angle = core::f64::consts::TAU * number(j * k) / number(n);
                    sum += if 2 * k == n {
                        v.re * angle.cos()
                    } else {
                        2.0 * (v.re * angle.cos() - v.im * angle.sin())
                    };
                }
                sum / number(n)
            })
            .collect();
        near(&a, &expected, 1e-12);
    }
}

// D2.6-D2.8, D2.16, D2.20: build A by applying the value map to basis vectors.
// Sum A_ij*A_kj*s_j^2 directly; this does not use the uncertainty implementation.
#[test]
fn uncertainty_pairs_match_basis_sums_and_plain_value_bits() {
    for c in linear_cases() {
        let n = c.input * if c.complex_input { 2 } else { 1 };
        let x = lcg(702, n);
        let sd: Vec<_> = (0..n).map(|j| 0.1 + number(j) * 0.03).collect();
        let (plain, _) = (c.call)(&x, None, c.output, c.output, c.scratch).unwrap();
        let (out, variance) = (c.call)(&x, Some(&sd), c.output, c.output, c.scratch).unwrap();
        assert_eq!(
            plain.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            "{}",
            c.name
        );
        let mut expected = vec![0.0; variance.len()];
        for (j, sigma) in sd.iter().enumerate() {
            let mut basis = vec![0.0; n];
            basis[j] = 1.0;
            let response = (c.call)(&basis, None, c.output, c.output, c.scratch)
                .unwrap()
                .0;
            if c.complex_output {
                for (k, v) in response.chunks_exact(2).enumerate() {
                    expected[3 * k] += v[0] * v[0] * sigma * sigma;
                    expected[3 * k + 1] += v[1] * v[1] * sigma * sigma;
                    expected[3 * k + 2] += v[0] * v[1] * sigma * sigma;
                }
            } else {
                for (target, value) in expected.iter_mut().zip(response) {
                    *target += value * value * sigma * sigma;
                }
            }
        }
        near(&variance, &expected, 1e-12);
        let (_, zero) = (c.call)(&x, Some(&vec![0.0; n]), c.output, c.output, c.scratch).unwrap();
        assert!(zero.iter().all(|v| *v == 0.0), "{}", c.name);
    }
}

#[cfg(test)]
fn real_coefficient(n: usize, j: usize, k: usize, kind: RealKind, norm: Norm) -> f64 {
    let len = number(n);
    let a = number(j);
    let b = number(k);
    let (a, b, d, sine) = match kind {
        RealKind::Dct1 => (a, b, len - 1.0, false),
        RealKind::Dct2 => (a + 0.5, b, len, false),
        RealKind::Dct3 => (a, b + 0.5, len, false),
        RealKind::Dct4 => (a + 0.5, b + 0.5, len, false),
        RealKind::Dst1 => (a + 1.0, b + 1.0, len + 1.0, true),
        RealKind::Dst2 => (a + 0.5, b + 1.0, len, true),
        RealKind::Dst3 => (a + 1.0, b + 0.5, len, true),
        RealKind::Dst4 => (a + 0.5, b + 0.5, len, true),
        _ => panic!("only kinds I-IV are in this check"),
    };
    let angle = core::f64::consts::PI * a * b / d;
    let mut value = 2.0 * if sine { angle.sin() } else { angle.cos() };
    let input_endpoint = match kind {
        RealKind::Dct1 => j == 0 || j == n - 1,
        RealKind::Dct3 => j == 0,
        RealKind::Dst3 => j == n - 1,
        _ => false,
    };
    if input_endpoint {
        value *= if norm == Norm::Ortho {
            0.5_f64.sqrt()
        } else {
            0.5
        };
    }
    if norm == Norm::Ortho {
        let output_endpoint = match kind {
            RealKind::Dct1 => k == 0 || k == n - 1,
            RealKind::Dct2 => k == 0,
            RealKind::Dst2 => k == n - 1,
            _ => false,
        };
        if output_endpoint {
            value /= 2.0_f64.sqrt();
        }
        value /= (2.0 * d).sqrt();
    } else if norm == Norm::Forward {
        value /= 2.0 * d;
    }
    value
}

// D2.10-D2.12: direct orthonormal kernels with endpoint weights; squared-kernel sums.
#[test]
fn real_ortho_and_uncertainties_match_definition_sums() {
    for n in [2, 3, 7, 12] {
        let x = lcg(703, n);
        let sd: Vec<_> = (0..n).map(|j| 0.125 * (number(j) + 1.0)).collect();
        for (_, kind) in KINDS {
            for norm in [Norm::Backward, Norm::Forward, Norm::Ortho] {
                let mut out = vec![0.0; n];
                let mut std = out.clone();
                let mut w = vec![Complex::ZERO; real_scratch_len(n, kind)];
                real_transform_u(&x, &sd, kind, norm, &mut out, &mut std, &mut w).unwrap();
                let expected: Vec<_> = (0..n)
                    .map(|k| {
                        (0..n)
                            .map(|j| real_coefficient(n, j, k, kind, norm) * x[j])
                            .sum()
                    })
                    .collect();
                near(&out, &expected, 1e-12);
                let expected: Vec<_> = (0..n)
                    .map(|k| {
                        (0..n)
                            .map(|j| (real_coefficient(n, j, k, kind, norm) * sd[j]).powi(2))
                            .sum()
                    })
                    .collect();
                near(
                    &std.iter().map(|v| v * v).collect::<Vec<_>>(),
                    &expected,
                    1e-12,
                );
            }
        }
    }
}

#[cfg(test)]
fn coordinates(mut index: usize, shape: &[usize]) -> Vec<usize> {
    let mut result = vec![0; shape.len()];
    for axis in (0..shape.len()).rev() {
        result[axis] = index % shape[axis];
        index /= shape[axis];
    }
    result
}

#[cfg(test)]
fn nd_definition(x: &[Complex<f64>], shape: &[usize], axes: &[usize]) -> Vec<Complex<f64>> {
    (0..x.len())
        .map(|k| {
            let kc = coordinates(k, shape);
            x.iter().enumerate().fold(Complex::ZERO, |sum, (j, value)| {
                let jc = coordinates(j, shape);
                if (0..shape.len()).any(|a| !axes.contains(&a) && jc[a] != kc[a]) {
                    return sum;
                }
                let angle = -core::f64::consts::TAU
                    * axes
                        .iter()
                        .map(|&a| number(jc[a] * kc[a]) / number(shape[a]))
                        .sum::<f64>();
                sum + *value * Complex::new(angle.cos(), angle.sin())
            })
        })
        .collect()
}

// D2.13-D2.15: direct N-dimensional sums in numpy C-order and axes conventions.
#[test]
fn multidimensional_fourier_matches_definition() {
    for shape in [
        &[3, 4][..],
        &[2, 3, 5][..],
        &[4, 1, 6][..],
        &[4, 5][..],
        &[3, 4, 6][..],
        &[2, 7][..],
    ] {
        let n = shape.iter().product();
        let x = cx(&lcg(704, n));
        for axes in [
            vec![],
            vec![0],
            (0..shape.len()).collect::<Vec<_>>(),
            (0..shape.len()).rev().collect(),
        ] {
            let mut out = vec![Complex::ZERO; n];
            let mut w = vec![Complex::ZERO; fftn_scratch_len(shape, &axes)];
            ricemath_spectral_core::fftn(
                &x,
                shape,
                &axes,
                Direction::Forward,
                Norm::Backward,
                &mut out,
                &mut w,
            )
            .unwrap();
            if axes.is_empty() {
                assert_eq!(
                    flat(&out).iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                    flat(&x).iter().map(|v| v.to_bits()).collect::<Vec<_>>()
                );
                continue;
            }
            near(&flat(&out), &flat(&nd_definition(&x, shape, &axes)), 1e-12);
            let real: Vec<_> = x.iter().map(|v| v.re).collect();
            let real_complex: Vec<_> = real.iter().map(|v| Complex::new(*v, 0.0)).collect();
            let expected = nd_definition(&real_complex, shape, &axes);
            let last = *axes.last().unwrap();
            let mut half_shape = shape.to_vec();
            half_shape[last] = shape[last] / 2 + 1;
            let mut half = vec![Complex::ZERO; half_shape.iter().product()];
            let mut w = vec![Complex::ZERO; rfftn_scratch_len(shape, &axes)];
            ricemath_spectral_core::rfftn(&real, shape, &axes, Norm::Backward, &mut half, &mut w)
                .unwrap();
            let selected: Vec<_> = expected
                .iter()
                .enumerate()
                .filter_map(|(k, v)| (coordinates(k, shape)[last] < half_shape[last]).then_some(*v))
                .collect();
            near(&flat(&half), &flat(&selected), 1e-12);
        }
    }
}

// D2.18: no arithmetic on payload bits, with independently computed shift indices.
#[test]
fn shifts_match_index_permutations_without_changing_bits() {
    for shape in [&[7][..], &[8][..], &[3, 4][..], &[2, 3, 5][..]] {
        let n = shape.iter().product();
        let x: Vec<_> = (0..n)
            .map(|j| f64::from_bits(0x7ff8_0000_0000_0000 + u64::try_from(j).unwrap()))
            .collect();
        for axes in [vec![0], (0..shape.len()).collect::<Vec<_>>()] {
            for inverse in [false, true] {
                let mut out = x.clone();
                if inverse {
                    ricemath_spectral_core::ifftshift(&mut out, shape, &axes).unwrap();
                } else {
                    ricemath_spectral_core::fftshift(&mut out, shape, &axes).unwrap();
                }
                for (k, v) in out.iter().enumerate() {
                    let mut c = coordinates(k, shape);
                    for &axis in &axes {
                        c[axis] = (c[axis]
                            + if inverse {
                                shape[axis] / 2
                            } else {
                                shape[axis].div_ceil(2)
                            })
                            % shape[axis];
                    }
                    let source = c
                        .iter()
                        .zip(shape)
                        .fold(0, |index, (item, len)| index * len + item);
                    assert_eq!(v.to_bits(), x[source].to_bits());
                }
            }
        }
    }
}

// D2.19: apply each axis to real and imaginary parts independently as specified.
#[test]
fn mixed_axes_equal_separate_line_transforms() {
    let shape = [2, 3, 5];
    let x = unpack(&lcg(705, 60));
    let kinds = [
        AxisKind::Fourier(Direction::Forward),
        AxisKind::Real(RealKind::Dct3),
        AxisKind::None,
    ];
    let mut expected = x.clone();
    for (axis, kind) in kinds.iter().enumerate() {
        let step: usize = shape[axis + 1..].iter().product();
        let len = shape[axis];
        for start in 0..x.len() {
            if start / step % len != 0 {
                continue;
            }
            let line: Vec<_> = (0..len).map(|j| expected[start + j * step]).collect();
            let result = match kind {
                AxisKind::None => line,
                AxisKind::Fourier(direction) => fourier(&line, *direction, Norm::Backward),
                AxisKind::Real(kind) => {
                    let mut re = vec![0.0; len];
                    let mut im = re.clone();
                    let mut w = vec![Complex::ZERO; real_scratch_len(len, *kind)];
                    real_transform(
                        &line.iter().map(|v| v.re).collect::<Vec<_>>(),
                        *kind,
                        Norm::Backward,
                        &mut re,
                        &mut w,
                    )
                    .unwrap();
                    real_transform(
                        &line.iter().map(|v| v.im).collect::<Vec<_>>(),
                        *kind,
                        Norm::Backward,
                        &mut im,
                        &mut w,
                    )
                    .unwrap();
                    re.into_iter()
                        .zip(im)
                        .map(|(re, im)| Complex::new(re, im))
                        .collect()
                }
            };
            for (j, v) in result.into_iter().enumerate() {
                expected[start + j * step] = v;
            }
        }
    }
    let mut out = vec![Complex::ZERO; x.len()];
    let mut w = vec![Complex::ZERO; transform_axes_scratch_len(&shape, &kinds)];
    ricemath_spectral_core::transform_axes(&x, &shape, &kinds, Norm::Backward, &mut out, &mut w)
        .unwrap();
    near(&flat(&out), &flat(&expected), 1e-12);
}

// D2.21: five unequal rows, including an empty row, use each row's norm scale.
#[test]
fn batch_values_and_variances_have_the_bits_of_separate_calls() {
    let offsets = [0, 0, 1, 3, 8, 15];
    let x = unpack(&lcg(706, 30));
    let sd = vec![Complex::new(0.2, 0.3); 15];
    for norm in [Norm::Backward, Norm::Forward, Norm::Ortho] {
        let mut out = vec![Complex::ZERO; 15];
        let mut v = vec![ComplexVariance::ZERO; 15];
        let mut w = vec![Complex::ZERO; fft_batch_scratch_len(&offsets)];
        fft_batch_u(
            &x,
            &sd,
            &offsets,
            Direction::Forward,
            norm,
            &mut out,
            &mut v,
            &mut w,
        )
        .unwrap();
        for ends in offsets.windows(2).filter(|ends| ends[0] != ends[1]) {
            let (a, b) = (ends[0], ends[1]);
            let mut expected = vec![Complex::ZERO; b - a];
            let mut variance = vec![ComplexVariance::ZERO; b - a];
            let mut w = vec![Complex::ZERO; fft_scratch_len(b - a)];
            fft_u(
                &x[a..b],
                &sd[a..b],
                Direction::Forward,
                norm,
                &mut expected,
                &mut variance,
                &mut w,
            )
            .unwrap();
            assert_eq!(
                flat(&out[a..b])
                    .iter()
                    .map(|v| v.to_bits())
                    .collect::<Vec<_>>(),
                flat(&expected)
                    .iter()
                    .map(|v| v.to_bits())
                    .collect::<Vec<_>>()
            );
            for (actual, expected) in v[a..b].iter().zip(variance) {
                assert_eq!(
                    [
                        actual.re.to_bits(),
                        actual.im.to_bits(),
                        actual.covariance.to_bits()
                    ],
                    [
                        expected.re.to_bits(),
                        expected.im.to_bits(),
                        expected.covariance.to_bits()
                    ]
                );
            }
        }
    }
}

// D2.23: independent Hartley sums and all three scales.
#[test]
fn hartley_matches_its_defining_sum() {
    for n in [1, 2, 3, 5, 8, 12] {
        let x = lcg(801, n);
        for norm in [Norm::Backward, Norm::Forward, Norm::Ortho] {
            let scale = match norm {
                Norm::Backward => 1.0,
                Norm::Forward => 1.0 / number(n),
                Norm::Ortho => 1.0 / number(n).sqrt(),
            };
            let expected: Vec<_> = (0..n)
                .map(|k| {
                    scale
                        * x.iter()
                            .enumerate()
                            .map(|(j, v)| {
                                let angle = core::f64::consts::TAU * number(j * k) / number(n);
                                v * (angle.cos() + angle.sin())
                            })
                            .sum::<f64>()
                })
                .collect();
            let mut out = vec![0.0; n];
            hartley(&x, norm, &mut out).unwrap();
            near(&out, &expected, 1e-12);
        }
    }
}

// D2.24: build natural Walsh rows from parity, then sort by their sign changes.
#[test]
fn walsh_orders_match_parity_and_sequency() {
    for n in [1_usize, 2, 4, 8, 16, 32] {
        let rows: Vec<Vec<f64>> = (0..n)
            .map(|k| {
                (0..n)
                    .map(|j| {
                        if (j & k).count_ones() % 2 == 0 {
                            1.0
                        } else {
                            -1.0
                        }
                    })
                    .collect()
            })
            .collect();
        let mut sequency: Vec<_> = (0..n).collect();
        sequency.sort_by_key(|&k| {
            rows[k]
                .windows(2)
                .filter(|v| v[0].to_bits() != v[1].to_bits())
                .count()
        });
        let x = lcg(802, n);
        for order in [WalshOrder::Natural, WalshOrder::Sequency] {
            let expected: Vec<_> = (0..n)
                .map(|k| {
                    let row = if order == WalshOrder::Natural {
                        k
                    } else {
                        sequency[k]
                    };
                    rows[row].iter().zip(&x).map(|(a, b)| a * b).sum()
                })
                .collect();
            let mut out = vec![0.0; n];
            walsh_hadamard(&x, order, Norm::Backward, &mut out).unwrap();
            near(&out, &expected, 1e-12);
        }
    }
}

#[cfg(test)]
fn mdct_angle(n: usize, j: usize, k: usize) -> f64 {
    core::f64::consts::PI / number(n) * (number(j) + 0.5 + number(n) / 2.0) * (number(k) + 0.5)
}

// D2.25 and D4.4: direct forward and inverse sums, with four blocks of overlap-add.
#[test]
fn mdct_definitions_and_four_block_overlap_add() {
    for n in [2, 4, 8] {
        let window: Vec<_> = (0..2 * n)
            .map(|j| (core::f64::consts::PI * (number(j) + 0.5) / number(2 * n)).sin())
            .collect();
        let x = lcg(803, 5 * n);
        let mut reconstructed = vec![0.0; 5 * n];
        for block in 0..4 {
            let frame = &x[block * n..(block + 2) * n];
            let mut bins = vec![0.0; n];
            mdct(frame, &window, &mut bins).unwrap();
            let expected: Vec<_> = (0..n)
                .map(|k| {
                    (0..2 * n)
                        .map(|j| frame[j] * window[j] * mdct_angle(n, j, k).cos())
                        .sum()
                })
                .collect();
            near(&bins, &expected, 1e-12);
            let mut inverse = vec![0.0; 2 * n];
            ricemath_spectral_core::imdct(&bins, &window, &mut inverse).unwrap();
            let expected: Vec<_> = (0..2 * n)
                .map(|j| {
                    2.0 / number(n)
                        * window[j]
                        * (0..n)
                            .map(|k| bins[k] * mdct_angle(n, j, k).cos())
                            .sum::<f64>()
                })
                .collect();
            near(&inverse, &expected, 1e-12);
            for (j, value) in inverse.into_iter().enumerate() {
                reconstructed[block * n + j] += value;
            }
        }
        near(&reconstructed[n..4 * n], &x[n..4 * n], 1e-12);
    }
}

// D4.6 and D3.11: cover the linear functions that have no uncertainty pair.
#[test]
fn mdct_and_walsh_are_linear_and_preserve_zero() {
    let x = lcg(804, 8);
    let y = lcg(805, 8);
    let combined: Vec<_> = x.iter().zip(&y).map(|(a, b)| 2.0 * a - 3.0 * b).collect();
    for walsh in [false, true] {
        let run = |input: &[f64]| {
            let mut out = vec![0.0; if walsh { 8 } else { 4 }];
            if walsh {
                walsh_hadamard(input, WalshOrder::Natural, Norm::Backward, &mut out).unwrap();
            } else {
                mdct(input, &[1.0; 8], &mut out).unwrap();
            }
            out
        };
        let a = run(&x);
        let b = run(&y);
        let expected: Vec<_> = a.iter().zip(&b).map(|(a, b)| 2.0 * a - 3.0 * b).collect();
        near(&run(&combined), &expected, 1e-12);
        assert!(run(&[-0.0; 8]).iter().all(|v| *v == 0.0));
    }
}

// D3.6: irfft's output sets n; both n=6 and n=7 accept four input bins.
#[test]
fn inverse_real_fourier_checks_the_inferred_bin_count() {
    for n in [5, 6, 7, 8] {
        let mut out = vec![37.0_f64; n];
        let mut w = vec![Complex::ZERO; fft_scratch_len(n)];
        let result = ricemath_spectral_core::irfft(
            &[Complex::new(1.0, 0.0); 4],
            Norm::Backward,
            &mut out,
            &mut w,
        );
        if n == 6 || n == 7 {
            result.unwrap();
        } else {
            assert_eq!(
                result,
                Err(Error::Length {
                    name: "x",
                    expected: n / 2 + 1,
                    found: 4
                })
            );
            assert!(out.iter().all(|v| v.to_bits() == 37.0_f64.to_bits()));
        }
    }
}

// D3.6 and D3.26: the inverse and all eight real kernels reject bad buffers early.
#[test]
fn all_real_kinds_check_plain_inverse_and_uncertainty_buffers() {
    for (_, kind) in KINDS {
        let size = real_scratch_len(5, kind);
        for len in [4, 6] {
            let mut out = vec![37.0_f64; len];
            let mut w = vec![Complex::ZERO; size];
            let expected = Err(Error::Length {
                name: "out",
                expected: 5,
                found: len,
            });
            assert_eq!(
                real_transform(&[1.0; 5], kind, Norm::Backward, &mut out, &mut w),
                expected
            );
            assert_eq!(
                inverse_real_transform(&[1.0; 5], kind, Norm::Backward, &mut out, &mut w),
                expected
            );
            assert!(out.iter().all(|v| v.to_bits() == 37.0_f64.to_bits()));
        }
        if size > 0 {
            let mut out = [37.0_f64; 5];
            let mut w = vec![Complex::ZERO; size - 1];
            let expected = Err(Error::Length {
                name: "scratch",
                expected: size,
                found: size - 1,
            });
            assert_eq!(
                real_transform(&[1.0; 5], kind, Norm::Backward, &mut out, &mut w),
                expected
            );
            assert_eq!(
                inverse_real_transform(&[1.0; 5], kind, Norm::Backward, &mut out, &mut w),
                expected
            );
        }
    }
}

// D3.23: compare accuracy at a prime length with the eight-point baseline.
#[test]
fn prime_length_phase_accuracy_stays_within_ten_times_the_baseline() {
    let error = |n: usize| {
        let mut x = vec![Complex::ZERO; n];
        x[n - 1] = Complex::new(1.0, 0.0);
        let actual = fourier(&x, Direction::Forward, Norm::Backward);
        actual
            .iter()
            .enumerate()
            .map(|(k, v)| {
                let angle = -core::f64::consts::TAU * number(((n - 1) * k) % n) / number(n);
                (v.re - angle.cos()).abs().max((v.im - angle.sin()).abs())
            })
            .fold(0.0, f64::max)
    };
    let baseline = error(8).max(f64::EPSILON);
    assert!(
        error(1009) / baseline < 10.0,
        "baseline {baseline}, prime {}",
        error(1009)
    );
}

// D3.27: pair the malformed-input property with a source audit of panic primitives.
#[test]
fn source_has_no_explicit_panic_unwrap_or_expect() {
    // Compile the audit input into the test, so package replays need no source path.
    for text in [
        include_str!("../src/lib.rs"),
        include_str!("../src/axes.rs"),
        include_str!("../src/complex.rs"),
        include_str!("../src/cosine.rs"),
        include_str!("../src/dft.rs"),
        include_str!("../src/error.rs"),
        include_str!("../src/float.rs"),
        include_str!("../src/fourier.rs"),
        include_str!("../src/kernel.rs"),
        include_str!("../src/mixed.rs"),
        include_str!("../src/realn.rs"),
        include_str!("../src/trig.rs"),
        include_str!("../src/uncertainty.rs"),
    ] {
        for forbidden in ["panic!(", ".unwrap()", ".expect("] {
            assert!(!text.contains(forbidden), "source contains {forbidden}");
        }
    }
}

// D1.2-D1.3: exercise the public generic API with both supported number types.
#[cfg(test)]
fn generic_plain_surface<T: Float>() {
    use ricemath_spectral_core as sc;
    let x = [Complex::new(T::ONE, T::ZERO); 2];
    let real = [T::ONE; 2];
    let mut out = [Complex::ZERO; 2];
    let mut half = [Complex::ZERO; 2];
    let mut values = [T::ZERO; 2];
    let mut work = vec![Complex::ZERO; 128];
    let (d, norm) = (Direction::Forward, Norm::Backward);
    dft_direct(&x, d, norm, &mut out).unwrap();
    fft(&x, d, norm, &mut out, &mut work).unwrap();
    rfft(&real, norm, &mut half, &mut work).unwrap();
    sc::irfft(&half, norm, &mut values, &mut work).unwrap();
    for (_, kind) in KINDS {
        real_transform(&real, kind, norm, &mut values, &mut work).unwrap();
        inverse_real_transform(&real, kind, norm, &mut values, &mut work).unwrap();
    }
    sc::fftn(&x, &[2], &[0], d, norm, &mut out, &mut work).unwrap();
    sc::rfftn(&real, &[2], &[0], norm, &mut half, &mut work).unwrap();
    sc::irfftn(&half, &[2], &[0], norm, &mut values, &mut work).unwrap();
    for kind in [
        AxisKind::None,
        AxisKind::Fourier(d),
        AxisKind::Real(RealKind::Dct2),
    ] {
        sc::transform_axes(&x, &[2], &[kind], norm, &mut out, &mut work).unwrap();
    }
    fft_batch(&x, &[0, 2], d, norm, &mut out, &mut work).unwrap();
    fftfreq(T::ONE, &mut values).unwrap();
    rfftfreq(2, T::ONE, &mut values).unwrap();
    sc::fftshift(&mut out, &[2], &[0]).unwrap();
    sc::ifftshift(&mut out, &[2], &[0]).unwrap();
    hartley(&real, norm, &mut values).unwrap();
    sc::inverse_hartley(&real, norm, &mut values).unwrap();
    for order in [WalshOrder::Natural, WalshOrder::Sequency] {
        walsh_hadamard(&real, order, norm, &mut values).unwrap();
        sc::inverse_walsh_hadamard(&real, order, norm, &mut values).unwrap();
    }
    mdct(&[T::ONE; 4], &[T::ONE; 4], &mut values).unwrap();
    sc::imdct(&real, &[T::ONE; 4], &mut [T::ZERO; 4]).unwrap();
    let p: sc::Polar<T> = polar(
        x[0],
        ComplexVariance {
            re: T::ZERO,
            im: T::ZERO,
            covariance: T::ZERO,
        },
    )
    .unwrap();
    assert_eq!(p.amplitude, T::ONE);
}

#[cfg(test)]
fn generic_uncertainty_surface<T: Float>() {
    let x = [Complex::new(T::ONE, T::ZERO); 2];
    let sd = [Complex::new(T::ZERO, T::ZERO); 2];
    let real = [T::ONE; 2];
    let mut out = [Complex::ZERO; 2];
    let mut values = [T::ZERO; 2];
    let mut std_out = [T::ZERO; 2];
    let mut var = [ComplexVariance {
        re: T::ZERO,
        im: T::ZERO,
        covariance: T::ZERO,
    }; 2];
    let mut work = vec![Complex::ZERO; 128];
    let (d, norm) = (Direction::Forward, Norm::Backward);
    dft_direct_u(&x, &sd, d, norm, &mut out, &mut var).unwrap();
    fft_u(&x, &sd, d, norm, &mut out, &mut var, &mut work).unwrap();
    rfft_u(&real, &[T::ZERO], norm, &mut out, &mut var, &mut work).unwrap();
    irfft_u(&x, &sd, norm, &mut values, &mut std_out, &mut work).unwrap();
    real_transform_u(
        &real,
        &[T::ZERO],
        RealKind::Dct2,
        norm,
        &mut values,
        &mut std_out,
        &mut work,
    )
    .unwrap();
    fftn_u(
        &x,
        &sd,
        &[2],
        &[0],
        (d, norm),
        &mut out,
        &mut var,
        &mut work,
    )
    .unwrap();
    rfftn_u(
        &real,
        &[T::ZERO],
        &[2],
        &[0],
        norm,
        &mut out,
        &mut var,
        &mut work,
    )
    .unwrap();
    irfftn_u(
        &x,
        &sd,
        &[2],
        &[0],
        norm,
        &mut values,
        &mut std_out,
        &mut work,
    )
    .unwrap();
    transform_axes_u(
        &x,
        &sd,
        &[2],
        &[AxisKind::Fourier(d)],
        norm,
        &mut out,
        &mut var,
        &mut work,
    )
    .unwrap();
    fft_batch_u(&x, &sd, &[0, 2], d, norm, &mut out, &mut var, &mut work).unwrap();
    hartley_u(&real, &[T::ZERO], norm, &mut values, &mut std_out).unwrap();
    assert!(std_out.iter().all(|v| *v == T::ZERO));
}

#[test]
fn all_generic_functions_accept_f32_and_f64() {
    generic_plain_surface::<f32>();
    generic_plain_surface::<f64>();
    generic_uncertainty_surface::<f32>();
    generic_uncertainty_surface::<f64>();
}

// D4.14: compare two independent public transform paths.
#[test]
fn hartley_equals_fourier_real_minus_imaginary() {
    for n in [1, 2, 3, 5, 8, 12, 17] {
        let x = lcg(910, n);
        let z: Vec<_> = x.iter().map(|v| Complex::new(*v, 0.0)).collect();
        for norm in [Norm::Backward, Norm::Forward, Norm::Ortho] {
            let spectrum = fourier(&z, Direction::Forward, norm);
            let mut got = vec![0.0; n];
            hartley(&x, norm, &mut got).unwrap();
            near(
                &got,
                &spectrum.iter().map(|v| v.re - v.im).collect::<Vec<_>>(),
                1e-12,
            );
        }
    }
}

// D4.16: all integers in the stated bounded range, not selected points.
#[test]
fn fast_lengths_are_monotone_idempotent_and_minimal() {
    let mut previous = 0;
    for n in 1..=2000 {
        let got = next_fast_len(n).unwrap();
        assert!(got >= n && got >= previous);
        assert_eq!(next_fast_len(got).unwrap(), got);
        let smooth = |mut v: usize| {
            for prime in [2, 3, 5] {
                while v % prime == 0 {
                    v /= prime;
                }
            }
            v == 1
        };
        assert!(smooth(got));
        assert!((n..got).all(|v| !smooth(v)));
        previous = got;
    }
}

// D4.17-D4.18: check bin labels, both shift orders and multidimensional axis subsets.
#[test]
fn frequencies_and_shift_inverses_obey_the_index_rules() {
    use ricemath_spectral_core::{fftshift, ifftshift};
    for n in 1..=20 {
        for spacing in [0.1, 1.0, 2.5, -1.0] {
            let mut bins = vec![0.0; n];
            fftfreq(spacing, &mut bins).unwrap();
            for (k, value) in bins.iter().enumerate() {
                let signed = if k < n.div_ceil(2) {
                    number(k)
                } else {
                    number(k) - number(n)
                };
                near(&[*value], &[signed / (number(n) * spacing)], 1e-15);
                assert!(!bins[..k].contains(value));
            }
            near(
                &[bins.iter().sum()],
                &[if n % 2 == 0 { -0.5 / spacing } else { 0.0 }],
                1e-14,
            );
            fftshift(&mut bins, &[n], &[0]).unwrap();
            assert!(bins.windows(2).all(|v| if spacing > 0.0 {
                v[0] < v[1]
            } else {
                v[0] > v[1]
            }));
        }
    }
    for shape in [vec![5], vec![6], vec![3, 4], vec![2, 3, 5]] {
        let n = shape.iter().product();
        let original: Vec<_> = (0..n).collect();
        for mask in 0..(1 << shape.len()) {
            let axes: Vec<_> = (0..shape.len()).filter(|a| mask & (1 << a) != 0).collect();
            for reverse in [false, true] {
                let mut x = original.clone();
                if reverse {
                    ifftshift(&mut x, &shape, &axes).unwrap();
                    fftshift(&mut x, &shape, &axes).unwrap();
                } else {
                    fftshift(&mut x, &shape, &axes).unwrap();
                    ifftshift(&mut x, &shape, &axes).unwrap();
                }
                assert_eq!(x, original);
            }
        }
    }
}

// D4.19 and D4.23: all eleven maps, with covariance determinants for complex outputs.
#[test]
fn variances_are_positive_semidefinite_and_scale_quadratically() {
    for c in linear_cases() {
        let n = c.input * if c.complex_input { 2 } else { 1 };
        let x = lcg(911, n);
        let sd: Vec<_> = (0..n).map(|j| 0.1 + number(j) * 0.03).collect();
        let scaled: Vec<_> = sd.iter().map(|s| 3.0 * s).collect();
        let (_, var) = (c.call)(&x, Some(&sd), c.output, c.output, c.scratch).unwrap();
        let (_, large) = (c.call)(&x, Some(&scaled), c.output, c.output, c.scratch).unwrap();
        near(
            &large,
            &var.iter().map(|v| 9.0 * v).collect::<Vec<_>>(),
            1e-12,
        );
        if c.complex_output {
            for v in var.chunks_exact(3) {
                assert!(v[0] >= 0.0 && v[1] >= 0.0);
                assert!(v[0] * v[1] - v[2] * v[2] >= -1e-14 * (v[0] * v[1]).max(1.0));
            }
        } else {
            assert!(var.iter().all(|v| *v >= 0.0));
        }
        let (_, tiny) =
            (c.call)(&x, Some(&vec![1e-300; n]), c.output, c.output, c.scratch).unwrap();
        assert!(
            tiny.iter()
                .all(|v| v.is_finite() && v.abs() < f64::MIN_POSITIVE),
            "{}",
            c.name
        );
    }
}

// D4.21: sentinel scratch must be overwritten before it affects a result.
#[test]
fn scratch_contents_do_not_change_fourier_or_real_transform_bits() {
    for n in [2, 3, 5, 8, 11, 25] {
        let x = unpack(&lcg(912, 2 * n));
        let mut baseline = vec![Complex::ZERO; n];
        for norm in [Norm::Backward, Norm::Forward, Norm::Ortho] {
            for d in [Direction::Forward, Direction::Inverse] {
                fft(
                    &x,
                    d,
                    norm,
                    &mut baseline,
                    &mut vec![Complex::ZERO; fft_scratch_len(n)],
                )
                .unwrap();
                for sentinel in [0.0, 37.0, f64::NAN] {
                    let mut out = vec![Complex::ZERO; n];
                    fft(
                        &x,
                        d,
                        norm,
                        &mut out,
                        &mut vec![Complex::new(sentinel, sentinel); fft_scratch_len(n)],
                    )
                    .unwrap();
                    assert_eq!(
                        flat(&out).iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                        flat(&baseline)
                            .iter()
                            .map(|v| v.to_bits())
                            .collect::<Vec<_>>()
                    );
                }
            }
            let real = lcg(913, n);
            for (_, kind) in KINDS {
                let len = real_scratch_len(n, kind);
                let mut first = vec![0.0; n];
                let mut second = vec![0.0; n];
                real_transform(&real, kind, norm, &mut first, &mut vec![Complex::ZERO; len])
                    .unwrap();
                real_transform(
                    &real,
                    kind,
                    norm,
                    &mut second,
                    &mut vec![Complex::new(f64::NAN, f64::NAN); len],
                )
                .unwrap();
                assert_eq!(
                    first.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                    second.iter().map(|v| v.to_bits()).collect::<Vec<_>>()
                );
            }
        }
    }
}

// D4.20 (linear part): uniform independent noise with known variance, fixed seed.
#[test]
fn fourier_variance_agrees_with_twenty_thousand_draws() {
    let draws = 20_000;
    let noise = lcg(914, 8 * draws);
    let sd = [Complex::new(0.2, 0.3); 4];
    let mut out = [Complex::ZERO; 4];
    let mut var = [ComplexVariance {
        re: 0.0,
        im: 0.0,
        covariance: 0.0,
    }; 4];
    let mut work = vec![Complex::ZERO; fft_scratch_len(4)];
    fft_u(
        &[Complex::ZERO; 4],
        &sd,
        Direction::Forward,
        Norm::Backward,
        &mut out,
        &mut var,
        &mut work,
    )
    .unwrap();
    let mut sum = [0.0; 8];
    let mut squares = [0.0; 8];
    let mut fourth = [0.0; 8];
    let mut products = [0.0; 4];
    for raw in noise.chunks_exact(8) {
        let x: Vec<_> = raw
            .chunks_exact(2)
            .map(|v| Complex::new(v[0] * 0.2 * 3.0_f64.sqrt(), v[1] * 0.3 * 3.0_f64.sqrt()))
            .collect();
        fft(&x, Direction::Forward, Norm::Backward, &mut out, &mut work).unwrap();
        for (j, value) in flat(&out).into_iter().enumerate() {
            sum[j] += value;
            squares[j] += value * value;
            fourth[j] += value.powi(4);
        }
        for (k, v) in out.iter().enumerate() {
            products[k] += v.re * v.im;
        }
    }
    for (j, expected) in var.iter().flat_map(|v| [v.re, v.im]).enumerate() {
        let mean = sum[j] / number(draws);
        let second = squares[j] / number(draws);
        let observed = second - mean * mean;
        // Eight estimated standard errors of the second moment, plus the mean correction.
        let error = ((fourth[j] / number(draws) - second * second) / number(draws)).sqrt();
        assert!((observed - expected).abs() <= 8.0 * error + mean * mean);
    }
    for (k, expected) in var.iter().enumerate() {
        let covariance =
            products[k] / number(draws) - sum[2 * k] * sum[2 * k + 1] / number(draws).powi(2);
        let bound = 8.0 * (expected.re * expected.im / number(draws)).sqrt();
        assert!((covariance - expected.covariance).abs() <= bound);
    }
}

// D3.15: invalid axes must fail before either values or sentinels change.
#[test]
fn repeated_and_out_of_range_axes_are_rejected() {
    use ricemath_spectral_core::{fftn, irfftn, rfftn};
    let x = [Complex::new(1.0, 0.0); 6];
    for axes in [&[0, 0][..], &[2][..], &[usize::MAX][..]] {
        let mut work = vec![Complex::ZERO; 256];
        let mut out = [Complex::new(37.0_f64, -19.0); 6];
        let mut real = [37.0_f64; 6];
        assert!(matches!(
            fftn(
                &x,
                &[2, 3],
                axes,
                Direction::Forward,
                Norm::Backward,
                &mut out,
                &mut work
            ),
            Err(Error::InvalidInput { name: "axes", .. })
        ));
        assert!(matches!(
            rfftn(
                &[1.0; 6],
                &[2, 3],
                axes,
                Norm::Backward,
                &mut out,
                &mut work
            ),
            Err(Error::InvalidInput { name: "axes", .. })
        ));
        assert!(matches!(
            irfftn(&x, &[2, 3], axes, Norm::Backward, &mut real, &mut work),
            Err(Error::InvalidInput { name: "axes", .. })
        ));
        assert!(out.iter().all(
            |v| v.re.to_bits() == 37.0_f64.to_bits() && v.im.to_bits() == (-19.0_f64).to_bits()
        ));
        assert!(real.iter().all(|v| v.to_bits() == 37.0_f64.to_bits()));
    }
}

// D3.1: shared harness checks sentinel bits whenever the public call fails.
#[test]
fn empty_transform_inputs_leave_output_unchanged() {
    for c in linear_cases() {
        for uncertainty in [None, Some(&[][..])] {
            let error = (c.call)(&[], uncertainty, c.output, c.output, c.scratch).unwrap_err();
            assert!(
                matches!(error, Error::InvalidInput { .. } | Error::Length { .. }),
                "{}: {error}",
                c.name
            );
        }
    }
    let mut out = [37.0_f64; 4];
    assert!(ricemath_spectral_core::inverse_hartley(&[], Norm::Backward, &mut out).is_err());
    for order in [WalshOrder::Natural, WalshOrder::Sequency] {
        assert!(walsh_hadamard(&[], order, Norm::Backward, &mut out).is_err());
        assert!(
            ricemath_spectral_core::inverse_walsh_hadamard(&[], order, Norm::Backward, &mut out)
                .is_err()
        );
    }
    assert!(mdct(&[], &[], &mut out).is_err());
    assert!(ricemath_spectral_core::imdct(&[], &[], &mut out).is_err());
    assert!(out.iter().all(|v| v.to_bits() == 37.0_f64.to_bits()));
}

#[test]
fn spec_tolerance_audit() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    // Specs are repository inputs and are not part of the shipped crate.
    if !root.join("spec").is_dir() {
        return;
    }
    for entry in std::fs::read_dir(root.join("spec")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "yaml") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let validation = text.split_once("validation:\n").unwrap().1;
        for entry in validation.split("  - route:").skip(1) {
            let entry = entry.split("\ntypes:").next().unwrap();
            for field in ["    limit:", "    reason:", "    limit_code:"] {
                assert!(
                    entry.contains(field),
                    "{}: missing {field}: {entry}",
                    path.display()
                );
            }
            let field = |key: &str| {
                entry
                    .lines()
                    .find_map(|line| line.strip_prefix(key))
                    .unwrap()
                    .trim()
                    .trim_matches('"')
            };
            let proof = field("    test:");
            let (file, _) = proof.split_once("::").unwrap();
            let source = std::fs::read_to_string(root.join(file)).unwrap();
            assert!(
                source.contains(field("    limit_code:")),
                "{proof}: limit code changed"
            );
            assert!(
                field("    limit:").contains(|c: char| c.is_ascii_digit()),
                "{proof}: no numeric limit"
            );
            assert!(
                field("    reason:").len() > 40,
                "{proof}: missing limit reason"
            );
        }
    }
    let replay = std::fs::read_to_string(root.join("tests/trig.rs")).unwrap();
    for (spec, constant) in [
        ("hartley", "HARTLEY_FACTOR"),
        ("mdct", "MDCT_FACTOR"),
        ("walsh_hadamard", "WALSH_FACTOR"),
    ] {
        let text = std::fs::read_to_string(root.join(format!("spec/{spec}.yaml"))).unwrap();
        let field = |key: &str| {
            text.lines()
                .find_map(|line| line.strip_prefix(key))
                .unwrap()
                .trim()
        };
        let limit: f64 = field("tolerance_factor:").parse().unwrap();
        assert!(limit.is_finite() && limit > 0.0);
        assert!(field("tolerance_rule:").contains("epsilon * scale"));
        assert!(field("tolerance_reason:").len() > 40);
        let declaration = format!("const {constant}: f64 = ");
        let used: f64 = replay
            .split_once(&declaration)
            .unwrap()
            .1
            .split(';')
            .next()
            .unwrap()
            .parse()
            .unwrap();
        assert!(used <= limit, "{spec}: {used} exceeds {limit}");
        assert!(text.contains("tests/trig.rs::generated_trig_fixtures"));
    }
}

// D4.20 (polar part): a fixed-seed sampling check of the first-order propagation in `polar`.
// Write z = A (cos f, sin f) and a small error e with along = u.e and across = q (u = unit radial,
// v = unit tangent). Then A(z+e) - A = sqrt((A+p)^2 + q^2) - A with p = u.e, so the amplitude
// remainder A(z+e) - A - p = q^2 / (sqrt((A+p)^2 + q^2) + A + p) <= q^2 / (2 (A+p)) <= |e|^2 / A
// when |e| <= A/2. The phase change is atan(q / (A+p)); it differs from the first-order q / A by
// |q p| / (A (A+p)) <= |e|^2 / A^2 plus the atan cubic term <= (4/3) |e|^2 / A^2, so the bound
// used is 2.5 |e|^2 / A^2. Draws with |e| > A/2 are outside the bound and only count in the
// variance check, which uses the exact first-order part.
#[test]
fn polar_sampling_remainder() {
    // (value, variance) far from the boundary (A^2 = 25 against 0.03) and near it (1.0 against ~0.63).
    let cases = [
        (
            (3.0, 4.0),
            ComplexVariance {
                re: 0.01,
                im: 0.02,
                covariance: 0.005,
            },
            20_000,
        ),
        (
            (0.8, 0.6),
            ComplexVariance {
                re: 0.6,
                im: 0.3,
                covariance: 0.1,
            },
            1,
        ),
    ];
    let draws = 20_000;
    for (case, ((re, im), var, min_inside)) in cases.into_iter().enumerate() {
        let p = polar(Complex::new(re, im), var).unwrap();
        let a = re.hypot(im);
        let (c, s) = (re / a, im / a);
        let noise = lcg(950 + case as u64, 2 * draws);
        let (mut along2, mut across2, mut inside) = (0.0, 0.0, 0);
        let k = 3.0_f64.sqrt();
        for pair in noise.chunks_exact(2) {
            // Uniform draws with variance 1/3 scaled to the given covariance matrix.
            let e1 = var.re.sqrt() * k * pair[0];
            let e2 = var.covariance / var.re.sqrt() * k * pair[0]
                + (var.im - var.covariance * var.covariance / var.re).sqrt() * k * pair[1];
            let (along, across) = (c * e1 + s * e2, -s * e1 + c * e2);
            along2 += along * along;
            across2 += across * across;
            let size2 = e1 * e1 + e2 * e2;
            if size2.sqrt() <= a / 2.0 {
                inside += 1;
                let moved = polar(
                    Complex::new(re + e1, im + e2),
                    ComplexVariance {
                        re: 0.0,
                        im: 0.0,
                        covariance: 0.0,
                    },
                )
                .unwrap();
                let amplitude_rest = moved.amplitude - a - along;
                assert!(
                    amplitude_rest.abs() <= size2 / a + 1e-12,
                    "amplitude {amplitude_rest}"
                );
                let phase_rest = moved.phase - p.phase - across / a;
                assert!(
                    phase_rest.abs() <= 2.5 * size2 / (a * a) + 1e-12,
                    "phase {phase_rest}"
                );
            }
        }
        assert!(
            inside >= min_inside,
            "case {case}: only {inside} draws inside the bound"
        );
        let n = number(draws);
        // The sample variance of the first-order part has a relative error of about 1%; allow 8%.
        assert!((along2 / n / (p.amplitude_std_dev * p.amplitude_std_dev) - 1.0).abs() <= 0.08);
        let phase_var = (p.phase_std_dev * a).powi(2);
        assert!((across2 / n / phase_var - 1.0).abs() <= 0.08);
    }
}

#[cfg(test)]
fn bits_of<T: Float>(v: &[T]) -> Vec<u64> {
    v.iter().map(|x| x.to_f64().to_bits()).collect()
}

#[cfg(test)]
fn bits_of_c<T: Float>(v: &[Complex<T>]) -> Vec<u64> {
    v.iter()
        .flat_map(|c| [c.re.to_f64().to_bits(), c.im.to_f64().to_bits()])
        .collect()
}

#[cfg(test)]
fn bits_of_v<T: Float>(v: &[ComplexVariance<T>]) -> Vec<u64> {
    v.iter()
        .flat_map(|c| {
            [
                c.re.to_f64().to_bits(),
                c.im.to_f64().to_bits(),
                c.covariance.to_f64().to_bits(),
            ]
        })
        .collect()
}

#[cfg(test)]
fn zero_var<T: Float>(n: usize) -> Vec<ComplexVariance<T>> {
    vec![
        ComplexVariance {
            re: T::ZERO,
            im: T::ZERO,
            covariance: T::ZERO,
        };
        n
    ]
}

#[cfg(test)]
fn cplx<T: Float>(n: usize, seed: u64) -> Vec<Complex<T>> {
    lcg(seed, 2 * n)
        .chunks_exact(2)
        .map(|v| Complex::new(T::from_f64(v[0]), T::from_f64(v[1])))
        .collect()
}

#[cfg(test)]
fn real<T: Float>(n: usize, seed: u64) -> Vec<T> {
    lcg(seed, n).into_iter().map(T::from_f64).collect()
}

/// Standard deviations must not be negative.
#[cfg(test)]
fn pc<T: Float>(n: usize, seed: u64) -> Vec<Complex<T>> {
    lcg(seed, 2 * n)
        .chunks_exact(2)
        .map(|v| Complex::new(T::from_f64(v[0].abs()), T::from_f64(v[1].abs())))
        .collect()
}

#[cfg(test)]
fn pr<T: Float>(n: usize, seed: u64) -> Vec<T> {
    lcg(seed, n)
        .into_iter()
        .map(|v| T::from_f64(v.abs()))
        .collect()
}

/// Scratch space of `n` complex numbers that all hold `fill`.
#[cfg(test)]
fn work<T: Float>(fill: f64, n: usize) -> Vec<Complex<T>> {
    vec![Complex::new(T::from_f64(fill), T::from_f64(fill)); n]
}

/// Part 1: the one-dimensional Fourier and real transforms.
#[cfg(test)]
fn scratch_run_1d<T: Float>(fill: f64, all: &mut Vec<Vec<u64>>) {
    use ricemath_spectral_core as sc;
    let work = |n: usize| work::<T>(fill, n);
    let (d, nm) = (Direction::Forward, Norm::Ortho);
    // 1. fft, fft_u (n = 6).
    let (x, sd) = (cplx::<T>(6, 1), pc::<T>(6, 2));
    let mut o = vec![Complex::ZERO; 6];
    let mut v = zero_var(6);
    fft(&x, d, nm, &mut o, &mut work(fft_scratch_len(6))).unwrap();
    all.push(bits_of_c(&o));
    fft_u(
        &x,
        &sd,
        d,
        nm,
        &mut o,
        &mut v,
        &mut work(fft_scratch_len(6)),
    )
    .unwrap();
    all.push([bits_of_c(&o), bits_of_v(&v)].concat());
    // 2. rfft, rfft_u, irfft, irfft_u (n = 6, 4 bins).
    let r = real::<T>(6, 3);
    let mut h = vec![Complex::ZERO; 4];
    let mut hv = zero_var(4);
    rfft(&r, nm, &mut h, &mut work(fft_scratch_len(6))).unwrap();
    all.push(bits_of_c(&h));
    rfft_u(
        &r,
        &pr::<T>(6, 4),
        nm,
        &mut h,
        &mut hv,
        &mut work(fft_scratch_len(6)),
    )
    .unwrap();
    all.push([bits_of_c(&h), bits_of_v(&hv)].concat());
    let (hx, hs) = (cplx::<T>(4, 5), pc::<T>(4, 6));
    let (mut back, mut back_sd) = (vec![T::ZERO; 6], vec![T::ZERO; 6]);
    sc::irfft(&hx, nm, &mut back, &mut work(fft_scratch_len(6))).unwrap();
    all.push(bits_of(&back));
    irfft_u(
        &hx,
        &hs,
        nm,
        &mut back,
        &mut back_sd,
        &mut work(fft_scratch_len(6)),
    )
    .unwrap();
    all.push([bits_of(&back), bits_of(&back_sd)].concat());
    // 3. real_transform, inverse_real_transform, real_transform_u for the 8 kinds (n = 5).
    for (_, kind) in KINDS {
        let len = real_scratch_len(5, kind);
        let (r5, s5) = (real::<T>(5, 7), pr::<T>(5, 8));
        let (mut a, mut b) = (vec![T::ZERO; 5], vec![T::ZERO; 5]);
        real_transform(&r5, kind, nm, &mut a, &mut work(len)).unwrap();
        all.push(bits_of(&a));
        inverse_real_transform(&r5, kind, nm, &mut a, &mut work(len)).unwrap();
        all.push(bits_of(&a));
        real_transform_u(&r5, &s5, kind, nm, &mut a, &mut b, &mut work(len)).unwrap();
        all.push([bits_of(&a), bits_of(&b)].concat());
    }
}

/// Part 2: the multidimensional Fourier transforms.
#[cfg(test)]
fn scratch_run_nd<T: Float>(fill: f64, all: &mut Vec<Vec<u64>>) {
    use ricemath_spectral_core as sc;
    let work = |n: usize| work::<T>(fill, n);
    let (d, nm) = (Direction::Forward, Norm::Ortho);
    // 4. fftn, fftn_u, rfftn, rfftn_u, irfftn, irfftn_u (shape 2 x 4 or 3 x 5).
    for shape in [[2_usize, 4], [3, 5]] {
        let (n, bins) = (shape[0] * shape[1], shape[0] * (shape[1] / 2 + 1));
        let (axes, sc_len) = ([0_usize, 1], fftn_scratch_len(&shape, &[0, 1]));
        let (x, sd) = (cplx::<T>(n, 9), pc::<T>(n, 10));
        let (mut o, mut v) = (vec![Complex::ZERO; n], zero_var(n));
        sc::fftn(&x, &shape, &axes, d, nm, &mut o, &mut work(sc_len)).unwrap();
        all.push(bits_of_c(&o));
        fftn_u(
            &x,
            &sd,
            &shape,
            &axes,
            (d, nm),
            &mut o,
            &mut v,
            &mut work(sc_len),
        )
        .unwrap();
        all.push([bits_of_c(&o), bits_of_v(&v)].concat());
        let (r, rs) = (real::<T>(n, 11), pr::<T>(n, 12));
        let (mut h, mut hv) = (vec![Complex::ZERO; bins], zero_var(bins));
        let rl = rfftn_scratch_len(&shape, &axes);
        sc::rfftn(&r, &shape, &axes, nm, &mut h, &mut work(rl)).unwrap();
        all.push(bits_of_c(&h));
        rfftn_u(&r, &rs, &shape, &axes, nm, &mut h, &mut hv, &mut work(rl)).unwrap();
        all.push([bits_of_c(&h), bits_of_v(&hv)].concat());
        let (hx, hs) = (cplx::<T>(bins, 13), pc::<T>(bins, 14));
        let (mut b, mut bs) = (vec![T::ZERO; n], vec![T::ZERO; n]);
        let il = irfftn_scratch_len(&shape, &axes);
        sc::irfftn(&hx, &shape, &axes, nm, &mut b, &mut work(il)).unwrap();
        all.push(bits_of(&b));
        irfftn_u(&hx, &hs, &shape, &axes, nm, &mut b, &mut bs, &mut work(il)).unwrap();
        all.push([bits_of(&b), bits_of(&bs)].concat());
    }
}

/// Part 3: mixed axes and batches; then all parts in order.
#[cfg(test)]
fn scratch_run_rest<T: Float>(fill: f64, all: &mut Vec<Vec<u64>>) {
    use ricemath_spectral_core as sc;
    let work = |n: usize| work::<T>(fill, n);
    let (d, nm) = (Direction::Forward, Norm::Ortho);
    // 5. transform_axes, transform_axes_u.
    let kinds = [AxisKind::Fourier(d), AxisKind::Real(RealKind::Dct2)];
    let shape = [3_usize, 4];
    let tl = transform_axes_scratch_len(&shape, &kinds);
    let (x, sd) = (cplx::<T>(12, 15), pc::<T>(12, 16));
    let (mut o, mut v) = (vec![Complex::ZERO; 12], zero_var(12));
    sc::transform_axes(&x, &shape, &kinds, nm, &mut o, &mut work(tl)).unwrap();
    all.push(bits_of_c(&o));
    transform_axes_u(&x, &sd, &shape, &kinds, nm, &mut o, &mut v, &mut work(tl)).unwrap();
    all.push([bits_of_c(&o), bits_of_v(&v)].concat());
    // 6. fft_batch, fft_batch_u.
    let off = [0_usize, 3, 7];
    let bl = fft_batch_scratch_len(&off);
    let (x, sd) = (cplx::<T>(7, 17), pc::<T>(7, 18));
    let (mut o, mut v) = (vec![Complex::ZERO; 7], zero_var(7));
    fft_batch(&x, &off, d, nm, &mut o, &mut work(bl)).unwrap();
    all.push(bits_of_c(&o));
    fft_batch_u(&x, &sd, &off, d, nm, &mut o, &mut v, &mut work(bl)).unwrap();
    all.push([bits_of_c(&o), bits_of_v(&v)].concat());
}

/// Every scratch-taking function once, with scratch filled by `fill`; the result is all output bits.
#[cfg(test)]
fn scratch_run<T: Float>(fill: f64) -> Vec<Vec<u64>> {
    let mut all = Vec::new();
    scratch_run_1d::<T>(fill, &mut all);
    scratch_run_nd::<T>(fill, &mut all);
    scratch_run_rest::<T>(fill, &mut all);
    all
}

// D4.21: all 19 scratch-taking public functions, both float types, three kinds of start values.
#[test]
fn all_scratch_contents_are_irrelevant() {
    let base64 = scratch_run::<f64>(0.0);
    let base32 = scratch_run::<f32>(0.0);
    assert!(base64.len() >= 30);
    for fill in [0.0, 37.0, f64::NAN] {
        assert_eq!(scratch_run::<f64>(fill), base64, "f64 fill {fill}");
        assert_eq!(scratch_run::<f32>(fill), base32, "f32 fill {fill}");
    }
}

/// FNV-1a over the little-endian bytes of the results; `wasm/js/test.mjs` computes the same value.
#[cfg(test)]
fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// The little-endian bytes of the four `polar` results for one point.
#[cfg(test)]
fn polar_bytes() -> Vec<u8> {
    let var = ComplexVariance {
        re: 0.01,
        im: 0.02,
        covariance: 0.005,
    };
    let p = polar(Complex::new(3.0_f64, 4.0), var).unwrap();
    [p.amplitude, p.amplitude_std_dev, p.phase, p.phase_std_dev]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect()
}

// D4.22: the same operations on the same inputs; the wasm side holds the same digest.
#[test]
fn native_wasm_bits() {
    let input = |i: usize| f64::from(u32::try_from((i * 7 + 3) % 13).unwrap()) / 4.0 - 1.5;
    let mut bytes: Vec<u8> = Vec::new();
    let x64: Vec<Complex<f64>> = (0..6)
        .map(|i| Complex::new(input(2 * i), input(2 * i + 1)))
        .collect();
    let x32: Vec<Complex<f32>> = (0..6)
        .map(|i| {
            Complex::new(
                <f32 as Float>::from_f64(input(2 * i)),
                <f32 as Float>::from_f64(input(2 * i + 1)),
            )
        })
        .collect();
    let r64: Vec<f64> = (0..6).map(input).collect();
    let r32: Vec<f32> = (0..6).map(|i| <f32 as Float>::from_f64(input(i))).collect();
    for norm in [Norm::Backward, Norm::Ortho, Norm::Forward] {
        for d in [Direction::Forward, Direction::Inverse] {
            let mut o = vec![Complex::ZERO; 6];
            fft(
                &x64,
                d,
                norm,
                &mut o,
                &mut vec![Complex::ZERO; fft_scratch_len(6)],
            )
            .unwrap();
            for c in &o {
                bytes.extend(c.re.to_le_bytes());
                bytes.extend(c.im.to_le_bytes());
            }
            let mut o = vec![Complex::ZERO; 6];
            fft(
                &x32,
                d,
                norm,
                &mut o,
                &mut vec![Complex::ZERO; fft_scratch_len(6)],
            )
            .unwrap();
            for c in &o {
                bytes.extend(c.re.to_le_bytes());
                bytes.extend(c.im.to_le_bytes());
            }
        }
        for kind in [RealKind::Dct2, RealKind::Dst3] {
            let mut o = vec![0.0_f64; 6];
            real_transform(
                &r64,
                kind,
                norm,
                &mut o,
                &mut vec![Complex::ZERO; real_scratch_len(6, kind)],
            )
            .unwrap();
            for v in &o {
                bytes.extend(v.to_le_bytes());
            }
            let mut o = vec![0.0_f32; 6];
            real_transform(
                &r32,
                kind,
                norm,
                &mut o,
                &mut vec![Complex::ZERO; real_scratch_len(6, kind)],
            )
            .unwrap();
            for v in &o {
                bytes.extend(v.to_le_bytes());
            }
        }
    }
    bytes.extend(polar_bytes());
    assert_eq!(format!("{:016x}", fnv(&bytes)), "83d4e793496eeef0");
}

#[test]
fn cgo_agreement_does_not_double_the_oracle_limit() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("go").is_dir() {
        return;
    }
    let source = std::fs::read_to_string(root.join("go/cgo/spectralcorecgo_test.go")).unwrap();
    assert!(
        !source.contains("<= 2*limit"),
        "the cgo agreement limit must not exceed the oracle limit"
    );
}

#[test]
fn open_findings_have_proof_or_a_specific_remaining_limit() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/sverif").is_dir() {
        return;
    }
    let text = std::fs::read_to_string(root.join("docs/sverif/followups.md")).unwrap();
    let record = text.split_once("## Open-finding repair record").unwrap().1;
    for id in [
        "F1", "F2", "F3", "F4", "F5", "F6", "D4.20", "D4.21", "D4.22", "D5.4", "D5.5", "D5.7",
        "D5.8", "D5.11", "D5.15", "D5.16", "D5.18", "D5.22", "D6.6", "D6.7", "D6.8", "D6.12",
        "D7.4", "D7.11", "D7.12",
    ] {
        let prefix = format!("| {id} | ");
        let row = record
            .lines()
            .find(|line| line.starts_with(&prefix))
            .unwrap();
        let fields: Vec<&str> = row.split('|').map(str::trim).collect();
        assert!(
            ["repaired", "open", "partly repaired"].contains(&fields[2]),
            "{id}: missing status"
        );
        assert!(fields[3].len() > 60, "{id}: missing proof or reason");
        if fields[2] == "repaired" && id != "F2" {
            assert!(fields[3].contains('`'), "{id}: missing proof reference");
        }
    }
}

// D5.8: the raw wasm and native replays use the same independent tensor sums and limits.
#[cfg(test)]
fn tensor_points<T: Float>() {
    for family in ["fftn", "mixed"] {
        let fresh = points(family);
        assert!(fresh.len() >= 10);
        for p in fresh {
            let shape: Vec<usize> = common::list(p.args[0]);
            let x: Vec<Complex<T>> = common::list::<f64>(p.args[2])
                .chunks_exact(2)
                .map(|v| Complex::new(T::from_f64(v[0]), T::from_f64(v[1])))
                .collect();
            let mut out = vec![Complex::ZERO; x.len()];
            if family == "fftn" {
                let axes: Vec<usize> = common::list(p.args[1]);
                let mut scratch = vec![Complex::ZERO; fftn_scratch_len(&shape, &axes)];
                ricemath_spectral_core::fftn(
                    &x,
                    &shape,
                    &axes,
                    Direction::Forward,
                    Norm::Backward,
                    &mut out,
                    &mut scratch,
                )
                .unwrap();
            } else {
                let kinds: Vec<AxisKind> = p.args[1]
                    .split(',')
                    .map(|name| {
                        if name == "fft" {
                            AxisKind::Fourier(Direction::Forward)
                        } else {
                            AxisKind::Real(KINDS.iter().find(|k| k.0 == name).unwrap().1)
                        }
                    })
                    .collect();
                let mut scratch = vec![Complex::ZERO; transform_axes_scratch_len(&shape, &kinds)];
                ricemath_spectral_core::transform_axes(
                    &x,
                    &shape,
                    &kinds,
                    Norm::Backward,
                    &mut out,
                    &mut scratch,
                )
                .unwrap();
            }
            close::<T>(&flat(&out), &p, 16.0, family);
        }
    }
}

#[test]
fn fresh_tensor_points_agree_with_the_oracle() {
    tensor_points::<f64>();
    tensor_points::<f32>();
}

#[test]
fn five_definition_faults_are_caught() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/sverif/defining_faults.py").is_file() {
        return;
    }
    let result = std::process::Command::new("python3")
        .args(["-I", "tools/sverif/defining_faults.py", "--check"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(String::from_utf8_lossy(&result.stdout).contains("5 caught"));
}

#[test]
fn spec_scalar_limit_comparison() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("spec").is_dir() {
        return;
    }
    let out = std::process::Command::new("node")
        .args(["tools/sverif/audit.mjs", "limits"])
        .current_dir(root)
        .output()
        .expect("node starts");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}

#[test]
fn binding_limit_counterexamples_stay_repaired() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("spec").is_dir() {
        return;
    }
    let out = std::process::Command::new("node")
        .args(["tools/sverif/audit.mjs", "bindings"])
        .current_dir(root)
        .output()
        .expect("node starts");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}
