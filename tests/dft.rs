//! The seed functions against the fixtures.

#[cfg(test)]
mod common;

use ricemath_spectral_core::{
    Complex, ComplexVariance, Direction, Float, Norm, dft_direct, dft_direct_u,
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

#[cfg(test)]
fn replay<T: Float>() {
    for r in common::rows("dft") {
        let x = complex::<T>(r.args[2]);
        let norm = match r.args[1] {
            "backward" => Norm::Backward,
            "ortho" => Norm::Ortho,
            _ => Norm::Forward,
        };
        let mut out = vec![Complex::ZERO; x.len()];
        dft_direct(&x, direction(r.args[0]), norm, &mut out).unwrap();
        let got: Vec<T> = out.iter().flat_map(|v| [v.re, v.im]).collect();
        close(&got, &r, 8.0);
    }
    for r in common::rows("dft_u") {
        let std_dev = complex::<T>(r.args[1]);
        let n = std_dev.len();
        let x = vec![Complex::new(T::ONE, T::ZERO); n];
        let mut out = vec![Complex::ZERO; n];
        let mut variance = vec![ComplexVariance::ZERO; n];
        let way = direction(r.args[0]);
        dft_direct_u(&x, &std_dev, way, Norm::Backward, &mut out, &mut variance).unwrap();
        let square = |v: &ComplexVariance<T>| [v.re, v.im, v.covariance];
        let mut got: Vec<T> = variance.iter().flat_map(square).collect();
        if way == Direction::Inverse {
            // The rows have no factor; the inverse has 1 / n, so its square goes back out.
            let n = T::from_f64(f64::from(u32::try_from(n).unwrap()));
            for v in &mut got {
                *v = *v * n * n;
            }
        }
        close(&got, &r, 16.0);
        let mut plain = vec![Complex::ZERO; n];
        dft_direct(&x, way, Norm::Backward, &mut plain).unwrap();
        assert_eq!(out, plain);
    }
}

#[test]
fn the_direct_sums_replay_the_fixtures() {
    replay::<f64>();
    replay::<f32>();
}

#[test]
fn input_rules() {
    let one = [Complex::new(1.0, 0.0); 2];
    let (mut out, mut variance) = ([Complex::ZERO; 2], [ComplexVariance::ZERO; 2]);
    let (way, norm) = (Direction::Forward, Norm::Backward);
    assert!(dft_direct::<f64>(&[], way, norm, &mut []).is_err());
    assert!(dft_direct(&one, way, norm, &mut out[..1]).is_err());
    let bad = [Complex::new(f64::NAN, 0.0); 2];
    assert!(dft_direct(&bad, way, norm, &mut out).is_err());
    for s in [-1.0, f64::NAN, f64::INFINITY] {
        let std_dev = [Complex::new(0.0, s)];
        let e = dft_direct_u(&one, &std_dev, way, norm, &mut out, &mut variance).unwrap_err();
        assert!(e.to_string().contains("std_dev"));
    }
    let long = [Complex::ZERO; 3];
    let e = dft_direct_u(&one, &long, way, norm, &mut out, &mut variance).unwrap_err();
    assert!(e.to_string().contains("std_dev"));
    dft_direct_u(&one, &long[..1], way, norm, &mut out, &mut variance).unwrap();
    assert_eq!(variance, [ComplexVariance::ZERO; 2]);
}
