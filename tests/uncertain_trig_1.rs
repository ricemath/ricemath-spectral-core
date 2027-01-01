//! The forms with uncertainty of the Walsh-Hadamard transform and the MDCT: same values, exact linear propagation.
#![cfg(test)]

use ricemath_spectral_core::{
    Norm, WalshOrder, imdct, imdct_u, inverse_walsh_hadamard, inverse_walsh_hadamard_u, mdct,
    mdct_u, walsh_hadamard, walsh_hadamard_u,
};

const SD: [f64; 4] = [0.1, 0.2, 0.3, 0.4];
const X: [f64; 4] = [1.0, -2.0, 3.5, 0.25];

#[cfg(test)]
fn close(a: f64, b: f64) {
    let scale = b.abs().max(1.0);
    assert!((a - b).abs() <= 1e-12 * scale, "{a} {b}");
}

#[test]
fn walsh_hadamard_u_has_plain_values_and_exact_spread() {
    for order in [WalshOrder::Natural, WalshOrder::Sequency] {
        for norm in [Norm::Backward, Norm::Forward, Norm::Ortho] {
            let (mut v, mut s, mut plain) = ([0.0; 4], [0.0; 4], [0.0; 4]);
            walsh_hadamard_u(&X, &SD, order, norm, &mut v, &mut s).unwrap();
            walsh_hadamard(&X, order, norm, &mut plain).unwrap();
            assert_eq!(v.map(f64::to_bits), plain.map(f64::to_bits));
            let mut var = [0.0; 4];
            for j in 0..4 {
                let mut e = [0.0; 4];
                e[j] = 1.0;
                let mut col = [0.0; 4];
                walsh_hadamard(&e, order, norm, &mut col).unwrap();
                for k in 0..4 {
                    var[k] += (col[k] * SD[j]).powi(2);
                }
            }
            for k in 0..4 {
                close(s[k], var[k].sqrt());
            }
        }
    }
}

#[test]
fn inverse_walsh_hadamard_u_has_plain_values_and_exact_spread() {
    let (mut v, mut s, mut plain) = ([0.0; 4], [0.0; 4], [0.0; 4]);
    inverse_walsh_hadamard_u(&X, &SD, WalshOrder::Natural, Norm::Backward, &mut v, &mut s).unwrap();
    inverse_walsh_hadamard(&X, WalshOrder::Natural, Norm::Backward, &mut plain).unwrap();
    assert_eq!(v.map(f64::to_bits), plain.map(f64::to_bits));
    let total: f64 = SD.iter().map(|d| d * d).sum::<f64>().sqrt() / 4.0;
    for x in &s {
        close(*x, total);
    }
}

#[test]
fn mdct_u_and_imdct_u_match_the_response_of_each_input() {
    let w = [0.5, 1.0, 0.8, 0.3];
    let (mut v, mut s, mut plain) = ([0.0; 2], [0.0; 2], [0.0; 2]);
    mdct_u(&X, &SD, &w, &mut v, &mut s).unwrap();
    mdct(&X, &w, &mut plain).unwrap();
    assert_eq!(v.map(f64::to_bits), plain.map(f64::to_bits));
    let mut var = [0.0; 2];
    for j in 0..4 {
        let mut e = [0.0; 4];
        e[j] = 1.0;
        let mut col = [0.0; 2];
        mdct(&e, &w, &mut col).unwrap();
        for k in 0..2 {
            var[k] += (col[k] * SD[j]).powi(2);
        }
    }
    for k in 0..2 {
        close(s[k], var[k].sqrt());
    }

    let c = [1.5, -0.5];
    let sc = [0.1, 0.3];
    let (mut v, mut s, mut plain) = ([0.0; 4], [0.0; 4], [0.0; 4]);
    imdct_u(&c, &sc, &w, &mut v, &mut s).unwrap();
    imdct(&c, &w, &mut plain).unwrap();
    assert_eq!(v.map(f64::to_bits), plain.map(f64::to_bits));
    let mut var = [0.0; 4];
    for j in 0..2 {
        let mut e = [0.0; 2];
        e[j] = 1.0;
        let mut col = [0.0; 4];
        imdct(&e, &w, &mut col).unwrap();
        for k in 0..4 {
            var[k] += (col[k] * sc[j]).powi(2);
        }
    }
    for k in 0..4 {
        close(s[k], var[k].sqrt());
    }
}

#[test]
fn bad_std_dev_and_lengths_are_errors() {
    let (mut v, mut s) = ([0.0; 4], [0.0; 4]);
    let n = WalshOrder::Natural;
    assert!(walsh_hadamard_u(&X, &[-1.0], n, Norm::Backward, &mut v, &mut s).is_err());
    assert!(walsh_hadamard_u(&X, &[0.1; 3], n, Norm::Backward, &mut v, &mut s).is_err());
    assert!(walsh_hadamard_u(&X, &[0.1], n, Norm::Backward, &mut v, &mut [0.0; 3]).is_err());
    assert!(mdct_u(&X, &[f64::NAN], &[1.0; 4], &mut [0.0; 2], &mut [0.0; 2]).is_err());
}

#[test]
fn walsh_input_errors_leave_both_outputs_unchanged() {
    for inverse in [false, true] {
        for sd in [&[-1.0][..], &[f64::NAN][..], &[0.1; 3][..], &[0.1][..]] {
            let (mut value, mut spread) = ([7.0; 4], [9.0; 3]);
            let result = if inverse {
                inverse_walsh_hadamard_u(
                    &X,
                    sd,
                    WalshOrder::Natural,
                    Norm::Backward,
                    &mut value,
                    &mut spread,
                )
            } else {
                walsh_hadamard_u(
                    &X,
                    sd,
                    WalshOrder::Natural,
                    Norm::Backward,
                    &mut value,
                    &mut spread,
                )
            };
            assert!(result.is_err());
            assert_eq!(value, [7.0; 4]);
            assert_eq!(spread, [9.0; 3]);
        }
    }
}
