//! The root table gives the same bits as the old code that called sin and cos in each butterfly.

use ricemath_spectral_core::{Complex, Direction, Float, Norm, fft, fft_scratch_len, rfft};

#[cfg(test)]
fn unit<T: Float>(index: usize, n: usize, direction: Direction) -> Complex<T> {
    let r = |v: usize| T::from_f64(f64::from(u32::try_from(v).unwrap()));
    let turns = if index > n / 2 {
        -(r(n - index) / r(n))
    } else {
        r(index) / r(n)
    };
    let (sin, cos) = (T::from_f64(core::f64::consts::TAU) * turns).sin_cos();
    match direction {
        Direction::Forward => Complex::new(cos, -sin),
        Direction::Inverse => Complex::new(cos, sin),
    }
}

#[cfg(test)]
fn root<T: Float>(index: usize, n: usize, direction: Direction) -> Complex<T> {
    let (zero, one) = (T::ZERO, T::ONE);
    let side = if direction == Direction::Forward {
        -one
    } else {
        one
    };
    if index == 0 {
        Complex::new(one, zero)
    } else if index * 2 == n {
        Complex::new(-one, zero)
    } else if index * 4 == n {
        Complex::new(zero, side)
    } else if index * 4 == n * 3 {
        Complex::new(zero, -side)
    } else {
        unit(index, n, direction)
    }
}

/// The old recursive transform of a length with factors 2, 3 and 5.
#[cfg(test)]
fn old_smooth<T: Float>(x: &[Complex<T>], direction: Direction) -> Vec<Complex<T>> {
    let n = x.len();
    let Some(r) = [2, 3, 5].into_iter().find(|p| n % p == 0) else {
        return x.to_vec();
    };
    let m = n / r;
    let mut out = Vec::new();
    for j in 0..r {
        let sub: Vec<_> = x.iter().skip(j).step_by(r).copied().collect();
        out.extend(old_smooth(&sub, direction));
    }
    for k in 0..m {
        let t: Vec<_> = (0..r)
            .map(|j| out[j * m + k] * root((j * k) % n, n, direction))
            .collect();
        for q in 0..r {
            let mut sum = Complex::ZERO;
            for (j, v) in t.iter().enumerate() {
                sum = sum + *v * root((j * q) % r, r, direction);
            }
            out[q * m + k] = sum;
        }
    }
    out
}

#[cfg(test)]
fn old_bluestein<T: Float>(x: &[Complex<T>], direction: Direction) -> Vec<Complex<T>> {
    let n = x.len();
    let m = (2 * n - 1).next_power_of_two();
    let flip = if direction == Direction::Forward {
        Direction::Inverse
    } else {
        Direction::Forward
    };
    let chirp = |j: usize| root::<T>(j * j % (2 * n), 2 * n, direction);
    let mut p = vec![Complex::ZERO; m];
    for (j, v) in x.iter().enumerate() {
        p[j] = *v * chirp(j);
    }
    let q = old_smooth(&p, direction);
    let mut b = vec![Complex::ZERO; m];
    for j in 0..n {
        let c = chirp(j);
        let c = Complex::new(c.re, -c.im);
        b[j] = c;
        b[(m - j) % m] = c;
    }
    let r = old_smooth(&b, direction);
    let prod: Vec<_> = q.iter().zip(&r).map(|(a, b)| *a * *b).collect();
    let back = old_smooth(&prod, flip);
    let scale = Complex::new(
        T::ONE / T::from_f64(f64::from(u32::try_from(m).unwrap())),
        T::ZERO,
    );
    (0..n).map(|k| back[k] * scale * chirp(k)).collect()
}

#[cfg(test)]
fn samples<T: Float>(n: usize) -> Vec<Complex<T>> {
    let tiny = [
        0.0, -0.0, 1.0e-310, -1.0e-310, 1.0e-40, 1.5, -2.25, 1.0e30, 3.0e-5,
    ];
    (0..n)
        .map(|i| {
            let a = tiny[i % tiny.len()] * (1.0 + f64::from(u32::try_from(i % 7).unwrap()));
            let b =
                tiny[(i * 5 + 3) % tiny.len()] - f64::from(u32::try_from(i % 3).unwrap()) * 0.37;
            Complex::new(T::from_f64(a), T::from_f64(b))
        })
        .collect()
}

#[cfg(test)]
fn check<T: Float>(n: usize, direction: Direction) {
    let x = samples::<T>(n);
    let old = if ricemath_spectral_core::next_fast_len(n) == Ok(n) {
        old_smooth(&x, direction)
    } else {
        old_bluestein(&x, direction)
    };
    let mut out = vec![Complex::ZERO; n];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(n)];
    fft(&x, direction, Norm::Ortho, &mut out, &mut scratch).unwrap();
    let c = T::ONE / T::from_f64(f64::from(u32::try_from(n).unwrap())).sqrt();
    let c = Complex::new(c, T::ZERO);
    for (k, (a, b)) in out.iter().zip(&old).enumerate() {
        let b = *b * c;
        let same = a.re.to_f64().to_bits() == b.re.to_f64().to_bits()
            && a.im.to_f64().to_bits() == b.im.to_f64().to_bits();
        assert!(same, "n={n} k={k}");
    }
}

#[test]
fn fft_bits_equal_old_code() {
    for n in [
        1, 2, 3, 4, 5, 6, 8, 9, 10, 12, 15, 16, 25, 30, 60, 64, 100, 125, 243, 256, 7, 11, 13, 17,
        31, 97, 101,
    ] {
        for d in [Direction::Forward, Direction::Inverse] {
            check::<f64>(n, d);
            check::<f32>(n, d);
        }
    }
}

#[test]
fn rfft_bits_equal_old_code() {
    for n in [8, 12, 15, 7, 13, 64] {
        let x: Vec<f64> = samples::<f64>(n).iter().map(|c| c.re).collect();
        let z: Vec<Complex<f64>> = x.iter().map(|v| Complex::new(*v, 0.0)).collect();
        let old = if n % 7 == 0 || n == 13 {
            old_bluestein(&z, Direction::Forward)
        } else {
            old_smooth(&z, Direction::Forward)
        };
        let mut s = vec![Complex::ZERO; fft_scratch_len(n)];
        let mut half = vec![Complex::ZERO; n / 2 + 1];
        rfft(&x, Norm::Backward, &mut half, &mut s).unwrap();
        for (k, (a, b)) in half.iter().zip(&old).enumerate() {
            assert_eq!(a.re.to_bits(), b.re.to_bits(), "n={n} k={k}");
            if k != 0 && 2 * k != n {
                assert_eq!(a.im.to_bits(), b.im.to_bits(), "n={n} k={k}");
            }
        }
    }
}
