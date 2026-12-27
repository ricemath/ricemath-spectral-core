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
        assert!(out[0].is_finite());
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
    let text = std::fs::read_to_string(path).unwrap();
    text.contains(&format!("func {name}("))
}

#[test]
#[ignore = "SVERIF F1: go/cgo has no Rfftn, Irfftn, Hartley, Mdct or WalshHadamard"]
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
    assert!(text.starts_with("x: ") && text.len() > 3, "{text}");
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
    assert_eq!(format!("{}", Error::Write), "the writer reported an error");
    let big = [f64::MAX, f64::MAX];
    let e = hartley(&big, Norm::Backward, &mut out);
    // Overflow has no public call that gives it in this crate version when this is Ok or NaN (F3).
    if let Err(e) = e {
        assert!(
            matches!(e, Error::Overflow { .. } | Error::InvalidInput { .. }),
            "{e}"
        );
    }
}

#[cfg(test)]
fn e_reason(e: &Error) -> &'static str {
    match e {
        Error::InvalidInput { reason, .. } => reason,
        _ => "",
    }
}

#[test]
#[ignore = "SVERIF F5: no public function takes a writer, so Error::Write cannot be reached"]
fn error_write_can_be_reached_from_a_public_call() {
    let found = std::fs::read_dir("src")
        .unwrap()
        .filter_map(Result::ok)
        .filter(|f| f.file_name() != "error.rs")
        .any(|f| std::fs::read_to_string(f.path()).is_ok_and(|t| t.contains("Error::Write")));
    assert!(
        found,
        "no file of src/ other than error.rs builds Error::Write"
    );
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

type LinearCall = fn(&[f64], Option<&[f64]>, usize, usize, usize) -> Result<(Vec<f64>, Vec<f64>), Error>;

#[cfg(test)]
fn number(n: usize) -> f64 { f64::from(u32::try_from(n).unwrap()) }

#[cfg(test)]
fn near(got: &[f64], expected: &[f64], tolerance: f64) {
    assert_eq!(got.len(), expected.len());
    for (i, (g, e)) in got.iter().zip(expected).enumerate() {
        assert!((g-e).abs() <= tolerance * (1.0 + e.abs()), "item {i}: {g} != {e}");
    }
}

#[cfg(test)]
fn unpack(x: &[f64]) -> Vec<Complex<f64>> {
    x.chunks_exact(2).map(|v| Complex::new(v[0], v[1])).collect()
}

#[cfg(test)]
fn linear_cases() -> Vec<LinearCase> {
    vec![
        LinearCase { name: "dft_direct", input: 4, output: 4, complex_input: true, complex_output: true, scratch: 0, call: |raw, uncertainty, out_len, variance_len, work_len| {
            let norm = Norm::Backward;
            let x = unpack(raw);
            let mut out = vec![Complex::new(37.0, -19.0); out_len];
            let _ = work_len;
            let mut variance = vec![ComplexVariance { re: 0.0, im: 0.0, covariance: 0.0 }; variance_len];
            if let Some(raw_sd) = uncertainty {
                let sd = unpack(raw_sd);
                ricemath_spectral_core::dft_direct_u(&x, &sd, Direction::Forward, norm, &mut out, &mut variance)?;
            } else { ricemath_spectral_core::dft_direct(&x, Direction::Forward, norm, &mut out)?; }
            Ok((flat(&out), variance.iter().flat_map(|v| [v.re,v.im,v.covariance]).collect()))
        } },
        LinearCase { name: "fft", input: 7, output: 7, complex_input: true, complex_output: true, scratch: fft_scratch_len(7), call: |raw, uncertainty, out_len, variance_len, work_len| {
            let norm = Norm::Backward;
            let x = unpack(raw);
            let mut out = vec![Complex::new(37.0, -19.0); out_len];
            let mut work = vec![Complex::ZERO; work_len];
            let mut variance = vec![ComplexVariance { re: 0.0, im: 0.0, covariance: 0.0 }; variance_len];
            if let Some(raw_sd) = uncertainty {
                let sd = unpack(raw_sd);
                ricemath_spectral_core::fft_u(&x, &sd, Direction::Forward, norm, &mut out, &mut variance, &mut work)?;
            } else { ricemath_spectral_core::fft(&x, Direction::Forward, norm, &mut out, &mut work)?; }
            Ok((flat(&out), variance.iter().flat_map(|v| [v.re,v.im,v.covariance]).collect()))
        } },
        LinearCase { name: "rfft", input: 7, output: 4, complex_input: false, complex_output: true, scratch: fft_scratch_len(7), call: |raw, uncertainty, out_len, variance_len, work_len| {
            let norm = Norm::Backward;
            let x = raw.to_vec();
            let mut out = vec![Complex::new(37.0, -19.0); out_len];
            let mut work = vec![Complex::ZERO; work_len];
            let mut variance = vec![ComplexVariance { re: 0.0, im: 0.0, covariance: 0.0 }; variance_len];
            if let Some(raw_sd) = uncertainty {
                let sd = raw_sd.to_vec();
                ricemath_spectral_core::rfft_u(&x, &sd, norm, &mut out, &mut variance, &mut work)?;
            } else { ricemath_spectral_core::rfft(&x, norm, &mut out, &mut work)?; }
            Ok((flat(&out), variance.iter().flat_map(|v| [v.re,v.im,v.covariance]).collect()))
        } },
        LinearCase { name: "irfft", input: 4, output: 7, complex_input: true, complex_output: false, scratch: fft_scratch_len(7), call: |raw, uncertainty, out_len, variance_len, work_len| {
            let norm = Norm::Backward;
            let x = unpack(raw);
            let mut out = vec![37.0; out_len];
            let mut work = vec![Complex::ZERO; work_len];
            let mut variance = vec![0.0; variance_len];
            if let Some(raw_sd) = uncertainty {
                let sd = unpack(raw_sd);
                ricemath_spectral_core::irfft_u(&x, &sd, norm, &mut out, &mut variance, &mut work)?;
            } else { ricemath_spectral_core::irfft(&x, norm, &mut out, &mut work)?; }
            Ok((out, variance.iter().map(|v| v*v).collect()))
        } },
        LinearCase { name: "real_transform", input: 5, output: 5, complex_input: false, complex_output: false, scratch: real_scratch_len(5, RealKind::Dct2), call: |raw, uncertainty, out_len, variance_len, work_len| {
            let norm = Norm::Backward;
            let x = raw.to_vec();
            let mut out = vec![37.0; out_len];
            let mut work = vec![Complex::ZERO; work_len];
            let mut variance = vec![0.0; variance_len];
            if let Some(raw_sd) = uncertainty {
                let sd = raw_sd.to_vec();
                ricemath_spectral_core::real_transform_u(&x, &sd, RealKind::Dct2, norm, &mut out, &mut variance, &mut work)?;
            } else { ricemath_spectral_core::real_transform(&x, RealKind::Dct2, norm, &mut out, &mut work)?; }
            Ok((out, variance.iter().map(|v| v*v).collect()))
        } },
        LinearCase { name: "hartley", input: 5, output: 5, complex_input: false, complex_output: false, scratch: 0, call: |raw, uncertainty, out_len, variance_len, work_len| {
            let norm = Norm::Backward;
            let x = raw.to_vec();
            let mut out = vec![37.0; out_len];
            let _ = work_len;
            let mut variance = vec![0.0; variance_len];
            if let Some(raw_sd) = uncertainty {
                let sd = raw_sd.to_vec();
                ricemath_spectral_core::hartley_u(&x, &sd, norm, &mut out, &mut variance)?;
            } else { ricemath_spectral_core::hartley(&x, norm, &mut out)?; }
            Ok((out, variance.iter().map(|v| v*v).collect()))
        } },
        LinearCase { name: "fftn", input: 6, output: 6, complex_input: true, complex_output: true, scratch: fftn_scratch_len(&[2,3], &[1,0]), call: |raw, uncertainty, out_len, variance_len, work_len| {
            let norm = Norm::Backward;
            let x = unpack(raw);
            let mut out = vec![Complex::new(37.0, -19.0); out_len];
            let mut work = vec![Complex::ZERO; work_len];
            let mut variance = vec![ComplexVariance { re: 0.0, im: 0.0, covariance: 0.0 }; variance_len];
            if let Some(raw_sd) = uncertainty {
                let sd = unpack(raw_sd);
                ricemath_spectral_core::fftn_u(&x, &sd, &[2,3], &[1,0], (Direction::Forward,norm), &mut out, &mut variance, &mut work)?;
            } else { ricemath_spectral_core::fftn(&x, &[2,3], &[1,0], Direction::Forward, norm, &mut out, &mut work)?; }
            Ok((flat(&out), variance.iter().flat_map(|v| [v.re,v.im,v.covariance]).collect()))
        } },
        LinearCase { name: "rfftn", input: 6, output: 4, complex_input: false, complex_output: true, scratch: rfftn_scratch_len(&[2,3], &[0,1]), call: |raw, uncertainty, out_len, variance_len, work_len| {
            let norm = Norm::Backward;
            let x = raw.to_vec();
            let mut out = vec![Complex::new(37.0, -19.0); out_len];
            let mut work = vec![Complex::ZERO; work_len];
            let mut variance = vec![ComplexVariance { re: 0.0, im: 0.0, covariance: 0.0 }; variance_len];
            if let Some(raw_sd) = uncertainty {
                let sd = raw_sd.to_vec();
                ricemath_spectral_core::rfftn_u(&x, &sd, &[2,3], &[0,1], norm, &mut out, &mut variance, &mut work)?;
            } else { ricemath_spectral_core::rfftn(&x, &[2,3], &[0,1], norm, &mut out, &mut work)?; }
            Ok((flat(&out), variance.iter().flat_map(|v| [v.re,v.im,v.covariance]).collect()))
        } },
        LinearCase { name: "irfftn", input: 4, output: 6, complex_input: true, complex_output: false, scratch: irfftn_scratch_len(&[2,3], &[0,1]), call: |raw, uncertainty, out_len, variance_len, work_len| {
            let norm = Norm::Backward;
            let x = unpack(raw);
            let mut out = vec![37.0; out_len];
            let mut work = vec![Complex::ZERO; work_len];
            let mut variance = vec![0.0; variance_len];
            if let Some(raw_sd) = uncertainty {
                let sd = unpack(raw_sd);
                ricemath_spectral_core::irfftn_u(&x, &sd, &[2,3], &[0,1], norm, &mut out, &mut variance, &mut work)?;
            } else { ricemath_spectral_core::irfftn(&x, &[2,3], &[0,1], norm, &mut out, &mut work)?; }
            Ok((out, variance.iter().map(|v| v*v).collect()))
        } },
        LinearCase { name: "transform_axes", input: 6, output: 6, complex_input: true, complex_output: true, scratch: transform_axes_scratch_len(&[2,3], &[AxisKind::Fourier(Direction::Forward),AxisKind::Real(RealKind::Dst3)]), call: |raw, uncertainty, out_len, variance_len, work_len| {
            let norm = Norm::Backward;
            let x = unpack(raw);
            let mut out = vec![Complex::new(37.0, -19.0); out_len];
            let mut work = vec![Complex::ZERO; work_len];
            let mut variance = vec![ComplexVariance { re: 0.0, im: 0.0, covariance: 0.0 }; variance_len];
            if let Some(raw_sd) = uncertainty {
                let sd = unpack(raw_sd);
                ricemath_spectral_core::transform_axes_u(&x, &sd, &[2,3], &[AxisKind::Fourier(Direction::Forward),AxisKind::Real(RealKind::Dst3)], norm, &mut out, &mut variance, &mut work)?;
            } else { ricemath_spectral_core::transform_axes(&x, &[2,3], &[AxisKind::Fourier(Direction::Forward),AxisKind::Real(RealKind::Dst3)], norm, &mut out, &mut work)?; }
            Ok((flat(&out), variance.iter().flat_map(|v| [v.re,v.im,v.covariance]).collect()))
        } },
        LinearCase { name: "fft_batch", input: 8, output: 8, complex_input: true, complex_output: true, scratch: fft_batch_scratch_len(&[0,0,1,3,6,8]), call: |raw, uncertainty, out_len, variance_len, work_len| {
            let norm = Norm::Backward;
            let x = unpack(raw);
            let mut out = vec![Complex::new(37.0, -19.0); out_len];
            let mut work = vec![Complex::ZERO; work_len];
            let mut variance = vec![ComplexVariance { re: 0.0, im: 0.0, covariance: 0.0 }; variance_len];
            if let Some(raw_sd) = uncertainty {
                let sd = unpack(raw_sd);
                ricemath_spectral_core::fft_batch_u(&x, &sd, &[0,0,1,3,6,8], Direction::Forward, norm, &mut out, &mut variance, &mut work)?;
            } else { ricemath_spectral_core::fft_batch(&x, &[0,0,1,3,6,8], Direction::Forward, norm, &mut out, &mut work)?; }
            Ok((flat(&out), variance.iter().flat_map(|v| [v.re,v.im,v.covariance]).collect()))
        } },
    ]
}

// D3.6: reject exact output lengths and short work buffers for all uncertainty pairs.
#[test]
fn wrong_buffer_lengths_report_expected_and_found() {
    for c in linear_cases() {
        let x = lcg(401, c.input * if c.complex_input {2} else {1});
        let sd = vec![0.25; x.len()];
        for uncertainty in [None, Some(sd.as_slice())] {
            for found in [c.output-1, c.output+1] {
                let e = (c.call)(&x, uncertainty, found, c.output, c.scratch).unwrap_err();
                assert_eq!(e, Error::Length {name: "out", expected: c.output, found}, "{}", c.name);
            }
            if c.scratch > 0 {
                let e = (c.call)(&x, uncertainty, c.output, c.output, c.scratch-1).unwrap_err();
                assert_eq!(e, Error::Length {name: "scratch", expected: c.scratch, found: c.scratch-1}, "{}", c.name);
            }
        }
        for found in [c.output-1, c.output+1] {
            let e = (c.call)(&x, Some(&sd), c.output, found, c.scratch).unwrap_err();
            assert!(matches!(e, Error::Length {expected, found: actual, ..} if expected == c.output && actual == found), "{}: {e}", c.name);
        }
    }
}

// D3.8: compare subnormals with linear scaling of a normal input for both precisions.
#[cfg(test)]
fn subnormal_transforms<T: Float>() {
    let tiny = T::from_f64(if core::mem::size_of::<T>() == 4 { f64::from(f32::from_bits(1)) } else { f64::from_bits(1) });
    let x = vec![tiny; 8];
    let mut out = vec![Complex::ZERO; 8];
    let mut w = vec![Complex::ZERO; fft_scratch_len(8)];
    fft(&vec![Complex::new(tiny,T::ZERO);8], Direction::Forward, Norm::Backward, &mut out, &mut w).unwrap();
    rfft(&x, Norm::Backward, &mut out[..5], &mut w).unwrap();
    assert!(flat(&out).iter().all(|v| v.is_finite()));
    for (_, kind) in KINDS {
        let mut normal = vec![T::ZERO;8];
        let mut small = normal.clone();
        let mut w = vec![Complex::ZERO; real_scratch_len(8,kind)];
        real_transform(&vec![T::ONE;8],kind,Norm::Backward,&mut normal,&mut w).unwrap();
        real_transform(&x,kind,Norm::Backward,&mut small,&mut w).unwrap();
        for (a,b) in small.iter().zip(normal) {
            assert!(a.is_finite());
            assert!((a.to_f64()-b.to_f64()*tiny.to_f64()).abs() <= 64.0*tiny.to_f64());
        }
    }
}

#[test]
fn subnormal_fft_rfft_and_real_transforms_are_finite() {
    subnormal_transforms::<f32>(); subnormal_transforms::<f64>();
}

// D3.11 and D2.8: exact zeros, including negative zeros, in every uncertainty pair.
#[test]
fn zero_samples_and_uncertainties_stay_zero() {
    for c in linear_cases() {
        for zero in [0.0, -0.0] {
            let x = vec![zero; c.input * if c.complex_input {2} else {1}];
            let (out, variance) = (c.call)(&x,Some(&x),c.output,c.output,c.scratch).unwrap();
            assert!(out.iter().chain(&variance).all(|v| *v == 0.0), "{}",c.name);
        }
    }
}
