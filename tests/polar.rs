//! The step from a complex value to amplitude and phase.

#[cfg(test)]
mod common;

use ricemath_spectral_core::{Complex, ComplexVariance, polar};

#[test]
fn polar_replays_the_fixtures() {
    let rows = common::rows("polar");
    assert_eq!(rows.len(), 12);
    for r in rows {
        let v: Vec<f64> = r.args.iter().map(|a| a.parse().unwrap()).collect();
        let variance = ComplexVariance {
            re: v[2],
            im: v[3],
            covariance: v[4],
        };
        let p = polar(Complex::new(v[0], v[1]), variance).unwrap();
        let expected: Vec<f64> = common::list(r.value);
        let got = [p.amplitude, p.amplitude_std_dev, p.phase, p.phase_std_dev];
        for (g, e) in got.into_iter().zip(expected) {
            assert!((g - e).abs() <= 1e-14 * (1.0 + e.abs()), "{g} {e}");
        }
    }
}

#[test]
fn a_value_that_is_zero_within_its_uncertainty_is_an_error() {
    let one = ComplexVariance {
        re: 1.0,
        im: 1.0,
        covariance: 0.0,
    };
    assert!(polar(Complex::new(0.5, 0.5), one).is_err());
    assert!(polar(Complex::ZERO, ComplexVariance::<f64>::ZERO).is_err());
    assert!(polar(Complex::new(f64::NAN, 0.0), one).is_err());
    let bad = ComplexVariance { re: -1.0, ..one };
    assert!(polar(Complex::new(5.0, 0.0), bad).is_err());
}

#[test]
fn polar_rejects_the_largest_covariance_axis() {
    // With diagonal entries 4 and 1, the eigenvalues are 4 and 1.
    // A squared amplitude of 2 is inside the largest uncertainty axis.
    for (re, im) in [(4.0_f64, 1.0_f64), (1.0, 4.0)] {
        let variance = ComplexVariance {
            re,
            im,
            covariance: 0.0,
        };
        let error = polar(Complex::new(2.0_f64.sqrt(), 0.0), variance).unwrap_err();
        assert_eq!(error.to_string(), "value: is zero within its uncertainty");
    }
    // Equal diagonal entries with nonzero covariance have eigenvalues 1 +/- 1/2.
    for covariance in [-0.5, 0.5] {
        let variance = ComplexVariance {
            re: 1.0,
            im: 1.0,
            covariance,
        };
        assert!(polar(Complex::new(1.0, 0.0), variance).is_err());
        assert!(polar(Complex::new(2.0, 0.0), variance).is_ok());
    }
}

#[test]
fn polar_zero_uncertainty_has_positive_zero_bits() {
    for covariance in [0.0_f64, -0.0_f64] {
        let variance = ComplexVariance {
            re: -0.0,
            im: -0.0,
            covariance,
        };
        let result = polar(Complex::new(3.0, 4.0), variance).unwrap();
        assert_eq!(result.amplitude_std_dev.to_bits(), 0.0_f64.to_bits());
        assert_eq!(result.phase_std_dev.to_bits(), 0.0_f64.to_bits());
    }
}

#[test]
fn polar_f32_replays_the_fixtures() {
    // The cgo polar replay already uses 32 epsilon for both widths.
    // This is narrower in epsilon units than the f64 component-relative limit.
    for r in common::rows("polar") {
        let v: Vec<f32> = r.args.iter().map(|a| a.parse().unwrap()).collect();
        let p = polar(
            Complex::new(v[0], v[1]),
            ComplexVariance {
                re: v[2],
                im: v[3],
                covariance: v[4],
            },
        )
        .unwrap();
        let expected: Vec<f64> = common::list(r.value);
        let got = [p.amplitude, p.amplitude_std_dev, p.phase, p.phase_std_dev];
        for (g, e) in got.into_iter().zip(expected) {
            assert!((f64::from(g) - e).abs() <= 32.0 * f64::from(f32::EPSILON) * (1.0 + e.abs()));
        }
    }
}
