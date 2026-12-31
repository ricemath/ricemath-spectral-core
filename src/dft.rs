//! The discrete Fourier transform by its defining sum: the reference of the fast methods.

use crate::{Complex, ComplexVariance, Error, Float};

/// Gives an error that names `x` when a result value is not finite.
pub(crate) fn check_result<T: Float>(
    values: impl Iterator<Item = Complex<T>>,
) -> Result<(), Error> {
    let mut all = values;
    if all.all(|v| v.re.is_finite() && v.im.is_finite()) {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name: "x",
            reason: "the result is beyond the float range",
        })
    }
}

/// The direction of a transform.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// The kernel is `e^(-2 pi i n k / N)`.
    Forward,
    /// The kernel is `e^(2 pi i n k / N)`.
    Inverse,
}

/// Which direction has the factor, with the names of numpy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Norm {
    /// The inverse transform has the factor `1 / N`.
    Backward,
    /// Both directions have the factor `1 / sqrt(N)`.
    Ortho,
    /// The forward transform has the factor `1 / N`.
    Forward,
}

/// An index as a float. The callers check that a length fits in 32 bits.
pub(crate) fn real<T: Float>(i: usize) -> T {
    T::from_f64(f64::from(u32::try_from(i).unwrap_or(u32::MAX)))
}

/// `e^(-+2 pi i index / n)` for `index < n`; the angle is at most half a turn.
pub(crate) fn unit<T: Float>(index: usize, n: usize, direction: Direction) -> Complex<T> {
    let turns = if index > n / 2 {
        -(real::<T>(n - index) / real(n))
    } else {
        real::<T>(index) / real(n)
    };
    let (sin, cos) = (T::from_f64(core::f64::consts::TAU) * turns).sin_cos();
    match direction {
        Direction::Forward => Complex::new(cos, -sin),
        Direction::Inverse => Complex::new(cos, sin),
    }
}

/// The kernel values of output `k`, for `n` = 0, 1, 2, ...
fn kernel<T: Float>(k: usize, n: usize, direction: Direction) -> impl Iterator<Item = Complex<T>> {
    let next = move |i: &usize| Some(if *i >= n - k { *i - (n - k) } else { *i + k });
    core::iter::successors(Some(0), next).map(move |i| unit(i, n, direction))
}

/// The factor of the norm.
pub(crate) fn factor<T: Float>(n: usize, direction: Direction, norm: Norm) -> T {
    match (norm, direction) {
        (Norm::Backward, Direction::Inverse) | (Norm::Forward, Direction::Forward) => {
            T::ONE / real(n)
        }
        (Norm::Ortho, _) => T::ONE / real::<T>(n).sqrt(),
        _ => T::ONE,
    }
}

/// Finds the frequencies in a list of complex samples by the plain definition of the transform. Use it for short inputs, or to check a fast method.
///
/// The transform of `x` by the defining sum:
/// `out[k] = c * sum over n of x[n] e^(-+2 pi i n k / N)`, where `c` comes from `norm`.
///
/// The work is `N * N`. The function is for short inputs and is the reference of the fast ones.
///
/// # Errors
/// [`Error::Length`] when `x` is empty or has more than `2^32 - 1` items, or when `out` does not
/// have the length of `x`; [`Error::InvalidInput`] naming `x` when `x` is not finite. The same error
/// comes when the result is beyond the float range (an overflow). After an overflow error `out` is
/// not trusted: it may hold infinite or NaN values.
///
/// # How it fits
///
/// [`fft`](crate::fft) gives the same result with a fast method and is the function for real work. This function is the reference of the fast methods. [`dft_direct_u`](crate::dft_direct_u) adds uncertainties. The method is the [discrete Fourier transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform).
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{Complex, Direction, Norm, dft_direct};
/// let x = [Complex::new(1.0, 0.0), Complex::new(2.0, 0.0)];
/// let mut out = [Complex::ZERO; 2];
/// dft_direct(&x, Direction::Forward, Norm::Backward, &mut out)?;
/// assert_eq!(out[0].re, 3.0);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// method in `docs/methods/dft.md#dft_direct`
pub fn dft_direct<T: Float>(
    x: &[Complex<T>],
    direction: Direction,
    norm: Norm,
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    let n = x.len();
    if n == 0 || u32::try_from(n).is_err() {
        return Err(Error::Length {
            name: "x",
            expected: 1,
            found: n,
        });
    }
    if out.len() != n {
        return Err(Error::Length {
            name: "out",
            expected: n,
            found: out.len(),
        });
    }
    if !x.iter().all(|v| v.re.is_finite() && v.im.is_finite()) {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        });
    }
    let scale = Complex::new(factor(n, direction, norm), T::ZERO);
    for (k, to) in out.iter_mut().enumerate() {
        let terms = x.iter().zip(kernel(k, n, direction));
        *to = terms.fold(Complex::ZERO, |sum, (&v, w)| sum + v * w) * scale;
    }
    check_result(out.iter().copied())
}

/// Does the work of [`dft_direct`](crate::dft_direct) and also gives the uncertainty of each result. Use it when the samples have measurement errors.
///
/// `std_dev` has one item for each sample, or one item for all: the standard uncertainty of the
/// real part and of the imaginary part. The errors of two samples, and of the two parts of a
/// sample, are independent. The transform is linear, so `variance` is exact. `out` has the same
/// bits as the result of [`dft_direct`].
///
/// # Errors
/// The errors of [`dft_direct`], and an error that names `std_dev` or `variance` when a length is
/// wrong or a value is negative or not finite. The outputs are then unchanged.
///
/// # How it fits
///
/// [`fft_u`](crate::fft_u) does the same with a fast method. [`polar`](crate::polar) turns a result and its variance into an amplitude and a phase with their uncertainties. The rule is the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) of a linear map.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{Complex, ComplexVariance, Direction, Norm, dft_direct_u};
/// let x = [Complex::new(1.0, 0.0), Complex::new(2.0, 0.0)];
/// let std_dev = [Complex::new(3.0, 0.0), Complex::new(4.0, 0.0)];
/// let mut out = [Complex::ZERO; 2];
/// let mut variance = [ComplexVariance::ZERO; 2];
/// dft_direct_u(&x, &std_dev, Direction::Forward, Norm::Backward, &mut out, &mut variance)?;
/// assert_eq!(variance[0].re, 25.0);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// same as `dft_direct`
pub fn dft_direct_u<T: Float>(
    x: &[Complex<T>],
    std_dev: &[Complex<T>],
    direction: Direction,
    norm: Norm,
    out: &mut [Complex<T>],
    variance: &mut [ComplexVariance<T>],
) -> Result<(), Error> {
    let n = x.len();
    check_std_dev("std_dev", std_dev, n, |s| [s.re, s.im])?;
    if variance.len() != n {
        return Err(Error::Length {
            name: "variance",
            expected: n,
            found: variance.len(),
        });
    }
    dft_direct(x, direction, norm, out)?;
    let scale = factor::<T>(n, direction, norm);
    for (k, to) in variance.iter_mut().enumerate() {
        let mut sum = ComplexVariance::<T>::ZERO;
        for (s, w) in std_dev
            .iter()
            .cycle()
            .zip(kernel::<T>(k, n, direction))
            .take(n)
        {
            let (a, b) = (s.re * s.re, s.im * s.im);
            sum.re = sum.re + a * (w.re * w.re) + b * (w.im * w.im);
            sum.im = sum.im + a * (w.im * w.im) + b * (w.re * w.re);
            sum.covariance = sum.covariance + (a - b) * (w.re * w.im);
        }
        let square = scale * scale;
        *to = ComplexVariance {
            re: sum.re * square,
            im: sum.im * square,
            covariance: sum.covariance * square,
        };
    }
    no_nan("dft_direct_u", variances_of(variance).chain(parts_of(out)))
}

/// Checks a list of standard uncertainties: `n` values or one value for all.
pub(crate) fn check_std_dev<S: Copy, T: Float>(
    name: &'static str,
    values: &[S],
    n: usize,
    parts: impl Fn(S) -> [T; 2],
) -> Result<(), Error> {
    if values.len() != n && values.len() != 1 {
        return Err(Error::Length {
            name,
            expected: n,
            found: values.len(),
        });
    }
    let good = |v: &T| v.is_finite() && *v >= T::ZERO;
    if values.iter().all(|&s| parts(s).iter().all(good)) {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite and not negative",
        })
    }
}

/// Checks that a result has no NaN. A NaN in a result comes from an overflow (infinity minus infinity,
/// or zero times infinity) and is an error, never a value.
pub(crate) fn no_nan<T: Float>(
    function: &'static str,
    values: impl Iterator<Item = T>,
) -> Result<(), Error> {
    let mut all = values;
    if all.all(|v| v.partial_cmp(&v).is_some()) {
        Ok(())
    } else {
        Err(Error::Overflow { function })
    }
}

/// The values of a list of complex numbers, for [`no_nan`].
pub(crate) fn parts_of<T: Float>(list: &[Complex<T>]) -> impl Iterator<Item = T> + '_ {
    list.iter().flat_map(|v| [v.re, v.im])
}

/// The values of a list of variances, for [`no_nan`].
pub(crate) fn variances_of<T: Float>(list: &[ComplexVariance<T>]) -> impl Iterator<Item = T> + '_ {
    list.iter().flat_map(|v| [v.re, v.im, v.covariance])
}
