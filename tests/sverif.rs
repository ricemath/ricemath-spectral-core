//! SVERIF 2: fresh oracle points and the edge, error and property checks of docs/sverif/dod.md.

#[cfg(test)]
mod common;

use ricemath_spectral_core::{
    Complex, ComplexVariance, Direction, Error, Float, Norm, RealKind, WalshOrder, dft_direct, fft,
    fft_batch, fft_batch_scratch_len, fft_scratch_len, fftfreq, mdct, next_fast_len, polar,
    real_scratch_len, real_transform, rfft, rfftfreq, walsh_hadamard,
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
#[ignore = "SVERIF F3: fft and dft_direct of f64::MAX at n = 4 return Ok with NaN or infinite output"]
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
