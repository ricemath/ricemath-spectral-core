//! Real cosine and sine transforms through a phase-rotated Fourier transform.

use crate::dft::{check_std_dev, no_nan, real};
use crate::{Complex, Direction, Error, Float, Norm, fft, fft_scratch_len};

/// The cosine and sine transforms, with the conventions of `scipy.fft`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RealKind {
    /// Cosine type I; needs at least two samples.
    Dct1,
    /// Cosine type II.
    Dct2,
    /// Cosine type III.
    Dct3,
    /// Cosine type IV.
    Dct4,
    /// Sine type I.
    Dst1,
    /// Sine type II.
    Dst2,
    /// Sine type III.
    Dst3,
    /// Sine type IV.
    Dst4,
    /// Cosine type V; the sum of its definition has cost `n^2`.
    Dct5,
    /// Cosine type VI; cost `n^2`.
    Dct6,
    /// Cosine type VII; cost `n^2`.
    Dct7,
    /// Cosine type VIII; cost `n^2`.
    Dct8,
    /// Sine type V; cost `n^2`.
    Dst5,
    /// Sine type VI; cost `n^2`.
    Dst6,
    /// Sine type VII; cost `n^2`.
    Dst7,
    /// Sine type VIII; cost `n^2`.
    Dst8,
}

/// True for types V to VIII, which use the defining sum and no scratch.
pub(crate) fn extended(kind: RealKind) -> bool {
    matches!(
        kind,
        RealKind::Dct5
            | RealKind::Dct6
            | RealKind::Dct7
            | RealKind::Dct8
            | RealKind::Dst5
            | RealKind::Dst6
            | RealKind::Dst7
            | RealKind::Dst8
    )
}

/// Integer denominator of the angle in units of pi.
fn denominator(n: usize, kind: RealKind) -> usize {
    match kind {
        RealKind::Dct1 => n.saturating_sub(1),
        RealKind::Dst1 => n.saturating_add(1),
        _ => n,
    }
}

/// Complex items of scratch needed by all real transform functions for `n` samples.
///
/// The Fourier length is `2*(n-1)` for DCT-I, `2*(n+1)` for DST-I and `2*n` for
/// the other types. Scratch holds its input, output and [`fft_scratch_len`] items.
/// The result saturates at `usize::MAX` if it does not fit. Invalid sample counts
/// are rejected by the transform functions.
///
/// # How it fits
///
/// Call it before [`real_transform`](crate::real_transform), [`inverse_real_transform`](crate::inverse_real_transform) or [`real_transform_u`](crate::real_transform_u), and make a `scratch` slice of that length. [`fft_scratch_len`](crate::fft_scratch_len) gives the size for the Fourier transform inside.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{RealKind, real_scratch_len};
/// assert_eq!(real_scratch_len(4, RealKind::Dct2), 32);
/// ```
///
/// # References
///
/// method in `docs/methods/cosine.md#real_scratch_len`
#[must_use]
pub fn real_scratch_len(n: usize, kind: RealKind) -> usize {
    if extended(kind) {
        return 0;
    }
    let length = denominator(n, kind).saturating_mul(2);
    length
        .saturating_mul(2)
        .saturating_add(fft_scratch_len(length))
}

/// Checks an exact buffer length.
fn exact(name: &'static str, expected: usize, found: usize) -> Result<(), Error> {
    if expected == found {
        Ok(())
    } else {
        Err(Error::Length {
            name,
            expected,
            found,
        })
    }
}

/// Validates all inputs before any output is changed.
fn validate<T: Float>(
    x: &[T],
    kind: RealKind,
    out: &[T],
    scratch: &[Complex<T>],
) -> Result<(), Error> {
    let minimum = if kind == RealKind::Dct1 { 2 } else { 1 };
    if x.len() < minimum {
        return Err(Error::Length {
            name: "x",
            expected: minimum,
            found: x.len(),
        });
    }
    let length = denominator(x.len(), kind)
        .checked_mul(2)
        .ok_or(Error::Overflow {
            function: "real_transform",
        })?;
    if u32::try_from(length).is_err() {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "Fourier length must fit in 32 bits",
        });
    }
    exact("out", x.len(), out.len())?;
    if x.iter().any(|v| !v.is_finite()) {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        });
    }
    let expected = real_scratch_len(x.len(), kind);
    if scratch.len() < expected {
        return Err(Error::Length {
            name: "scratch",
            expected,
            found: scratch.len(),
        });
    }
    Ok(())
}

/// Offsets of the sample and frequency indices in the defining kernel.
fn offsets<T: Float>(kind: RealKind) -> (T, T, usize) {
    let half = T::from_f64(0.5);
    match kind {
        RealKind::Dct2 => (half, T::ZERO, 0),
        RealKind::Dct3 => (T::ZERO, half, 0),
        RealKind::Dct4 | RealKind::Dst4 => (half, half, 0),
        RealKind::Dst1 => (T::ONE, T::ZERO, 1),
        RealKind::Dst2 => (half, T::ZERO, 1),
        RealKind::Dst3 => (T::ONE, half, 0),
        _ => (T::ZERO, T::ZERO, 0), // type I and, unused here, types V to VIII
    }
}

/// True for a sine kernel.
fn is_sine(kind: RealKind) -> bool {
    matches!(
        kind,
        RealKind::Dst1 | RealKind::Dst2 | RealKind::Dst3 | RealKind::Dst4
    )
}

/// Input weight, including orthogonal endpoint correction.
fn weight<T: Float>(n: usize, j: usize, kind: RealKind, norm: Norm) -> T {
    let endpoint = match kind {
        RealKind::Dct1 => j == 0 || j == n - 1,
        RealKind::Dct3 => j == 0,
        RealKind::Dst3 => j == n - 1,
        _ => false,
    };
    if endpoint {
        if norm == Norm::Ortho {
            T::from_f64(0.5).sqrt()
        } else {
            T::from_f64(0.5)
        }
    } else {
        T::ONE
    }
}

/// Output scale, including orthogonal endpoint correction.
fn scale<T: Float>(n: usize, k: usize, kind: RealKind, norm: Norm) -> T {
    let length = real::<T>(2 * denominator(n, kind));
    match norm {
        Norm::Backward => T::ONE,
        Norm::Forward => T::ONE / length,
        Norm::Ortho => {
            let endpoint = match kind {
                RealKind::Dct1 => k == 0 || k == n - 1,
                RealKind::Dct2 => k == 0,
                RealKind::Dst2 => k == n - 1,
                _ => false,
            };
            let correction = if endpoint {
                T::from_f64(2.0).sqrt()
            } else {
                T::ONE
            };
            T::ONE / (length.sqrt() * correction)
        }
    }
}

/// Negative complex rotation for an angle in radians.
fn turn<T: Float>(angle: T) -> Complex<T> {
    let (s, c) = angle.sin_cos();
    Complex::new(c, -s)
}

/// Computes a cosine or sine transform of real samples. The result is real. Choose the type with [`RealKind`](crate::RealKind).
///
/// Computes the DCT or DST of type I to IV with the conventions of `scipy.fft`.
///
/// The kernel is `2*cos(pi*(j+a)*(k+b)/d)` or `2*sin(...)`. The offsets
/// `(a,b)` are `(0,0)`, `(1/2,0)`, `(0,1/2)`, `(1/2,1/2)` for cosine I to IV,
/// and `(1,1)`, `(1/2,1)`, `(1,1/2)`, `(1/2,1/2)` for sine I to IV.
/// `d` is `n-1` for DCT-I, `n+1` for DST-I, and `n` otherwise. DCT-I input
/// endpoints, DCT-III's first input and DST-III's last input have half weight.
/// Backward has no scale. Forward divides by `2*d`. Ortho divides by `sqrt(2*d)`
/// and applies the endpoint factors that make the matrix orthogonal.
/// The method uses one Fourier transform and takes O(n log n) work.
///
/// # Errors
/// An error names `x` for an empty or non-finite input, DCT-I with fewer than two
/// samples, or a Fourier length above `2^32-1`; `out` for a different length;
/// `scratch` for fewer than [`real_scratch_len`] complex items. Size arithmetic
/// can return [`Error::Overflow`]. Output is unchanged on input errors.
///
/// # How it fits
///
/// It uses one [`fft`](crate::fft) of length `2*n` (for type I, `2*(n-1)` or `2*(n+1)`). [`inverse_real_transform`](crate::inverse_real_transform) undoes it, [`real_transform_u`](crate::real_transform_u) adds uncertainties and [`transform_axes`](crate::transform_axes) applies it to one axis of an array. Methods: [discrete cosine transform](https://en.wikipedia.org/wiki/Discrete_cosine_transform) and [discrete sine transform](https://en.wikipedia.org/wiki/Discrete_sine_transform).
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{Complex, Norm, RealKind, real_scratch_len, real_transform};
/// let mut scratch = vec![Complex::ZERO; real_scratch_len(2, RealKind::Dct2)];
/// let mut out = [0.0; 2];
/// real_transform(&[1.0, 2.0], RealKind::Dct2, Norm::Backward, &mut out, &mut scratch)?;
/// assert_eq!(out[0], 6.0);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// method in `docs/methods/cosine.md#real_transform`
/// makhoul1980 (not read, algorithm)
/// scipy-fft (not read, see-also)
/// in the gap list: only the scipy documentation and makhoul1980, not read
/// no derivation
pub fn real_transform<T: Float>(
    x: &[T],
    kind: RealKind,
    norm: Norm,
    out: &mut [T],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    if extended(kind) {
        return crate::trig::trig_transform(x, kind, norm, out);
    }
    validate(x, kind, out, scratch)?;
    let n = x.len();
    let length = 2 * denominator(n, kind);
    let (input, rest) = scratch.split_at_mut(length);
    let (spectrum, work) = rest.split_at_mut(length);
    let (a, b, offset) = offsets::<T>(kind);
    let angle = T::from_f64(core::f64::consts::PI) / real(denominator(n, kind));
    input.fill(Complex::ZERO);
    for (j, (v, to)) in x.iter().zip(input.iter_mut()).enumerate() {
        let c = *v * weight(n, j, kind, norm);
        *to = Complex::new(c, T::ZERO) * turn(angle * real::<T>(j) * b);
    }
    fft(input, Direction::Forward, Norm::Backward, spectrum, work)?;
    for (k, to) in out.iter_mut().enumerate() {
        let q = k + offset;
        let v = spectrum.get(q).copied().unwrap_or(Complex::ZERO)
            * turn(angle * a * (real::<T>(q) + b));
        *to = T::from_f64(2.0) * if is_sine(kind) { -v.im } else { v.re } * scale(n, k, kind, norm);
    }
    Ok(())
}

/// Undoes [`real_transform`](crate::real_transform): it gives back the samples from the coefficients. Use the same `kind` and `norm` as for the forward call.
///
/// Inverts [`real_transform`] for the same `kind` and `norm`.
///
/// Types II and III are exchanged. Types I and IV invert themselves. Backward
/// and Forward exchange their scale; Ortho keeps its scale and endpoint weights.
///
/// # Errors
/// The same errors and buffer rules as [`real_transform`]. Output is unchanged
/// on input errors.
///
/// # How it fits
///
/// It is the inverse of [`real_transform`](crate::real_transform). For type II it runs type III, and the other way round. The methods are the [discrete cosine transform](https://en.wikipedia.org/wiki/Discrete_cosine_transform) and the [discrete sine transform](https://en.wikipedia.org/wiki/Discrete_sine_transform).
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{Complex, Norm, RealKind, real_scratch_len, inverse_real_transform};
/// let mut scratch = vec![Complex::ZERO; real_scratch_len(2, RealKind::Dct1)];
/// let mut out = [0.0; 2];
/// inverse_real_transform(&[3.0, -1.0], RealKind::Dct1, Norm::Backward, &mut out, &mut scratch)?;
/// assert_eq!(out, [1.0, 2.0]);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// same as `real_transform`
/// in the gap list: same-as `real_transform`, which is not complete
pub fn inverse_real_transform<T: Float>(
    x: &[T],
    kind: RealKind,
    norm: Norm,
    out: &mut [T],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    if extended(kind) {
        return crate::trig::inverse_trig_transform(x, kind, norm, out);
    }
    let inverse = match kind {
        RealKind::Dct2 => RealKind::Dct3,
        RealKind::Dct3 => RealKind::Dct2,
        RealKind::Dst2 => RealKind::Dst3,
        RealKind::Dst3 => RealKind::Dst2,
        other => other,
    };
    let norm = match norm {
        Norm::Backward => Norm::Forward,
        Norm::Forward => Norm::Backward,
        Norm::Ortho => Norm::Ortho,
    };
    real_transform(x, inverse, norm, out, scratch)
}

/// Does the work of [`real_transform`](crate::real_transform) and also gives the standard uncertainty of each coefficient. Use it when the samples have errors.
///
/// [`real_transform`] with exact standard uncertainties for independent sample errors.
///
/// `std_dev` has one finite, nonnegative value for all samples or one per sample.
/// For matrix `A`, `std_out[k] = sqrt(sum_j (A[k,j]*std_dev[j])^2)`.
/// A Fourier transform of weighted variances at twice the frequency computes the
/// sum through `cos^2(t)=(1+cos(2t))/2` and `sin^2(t)=(1-cos(2t))/2`.
/// Values have the same bits as [`real_transform`]. Zero uncertainties give zero.
///
/// # Errors
/// The errors of [`real_transform`], plus `std_dev` for an invalid value or length
/// and `std_out` for a length different from `x`. Outputs are unchanged on input errors.
///
/// # How it fits
///
/// [`real_transform`](crate::real_transform) gives the same values without uncertainties. [`transform_axes_u`](crate::transform_axes_u) does the same on chosen axes of an array. The method is the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) of a linear map.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{Complex, Norm, RealKind, real_scratch_len, real_transform_u};
/// let mut scratch = vec![Complex::ZERO; real_scratch_len(2, RealKind::Dct2)];
/// let (mut out, mut std_out) = ([0.0; 2], [0.0; 2]);
/// real_transform_u(&[1.0, 2.0], &[0.0], RealKind::Dct2, Norm::Ortho,
///     &mut out, &mut std_out, &mut scratch)?;
/// assert_eq!(std_out, [0.0; 2]);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// same as `real_transform`
/// in the gap list: same-as `real_transform`, which is not complete
pub fn real_transform_u<T: Float>(
    x: &[T],
    std_dev: &[T],
    kind: RealKind,
    norm: Norm,
    out: &mut [T],
    std_out: &mut [T],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    if extended(kind) {
        crate::trig::trig_transform_u(x, std_dev, kind, norm, out, std_out)?;
        return no_nan(
            "real_transform_u",
            std_out.iter().copied().chain(out.iter().copied()),
        );
    }
    check_std_dev("std_dev", std_dev, x.len(), |s| [s, s])?;
    exact("std_out", x.len(), std_out.len())?;
    real_transform(x, kind, norm, out, scratch)?;
    uncertainty(std_dev, kind, norm, std_out, scratch)?;
    no_nan(
        "real_transform_u",
        std_out.iter().copied().chain(out.iter().copied()),
    )
}

/// Doubled-angle Fourier sum of weighted sample variances.
fn uncertainty<T: Float>(
    std_dev: &[T],
    kind: RealKind,
    norm: Norm,
    std_out: &mut [T],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let n = std_out.len();
    let length = 2 * denominator(n, kind);
    let (input, rest) = scratch.split_at_mut(length);
    let (spectrum, work) = rest.split_at_mut(length);
    let (a, b, offset) = offsets::<T>(kind);
    let angle = T::from_f64(core::f64::consts::TAU) / real(denominator(n, kind));
    let mut total = T::ZERO;
    input.fill(Complex::ZERO);
    for (j, to) in input.iter_mut().take(n).enumerate() {
        let s = std_dev
            .get(j)
            .or_else(|| std_dev.first())
            .copied()
            .unwrap_or(T::ZERO);
        let v = s * weight(n, j, kind, norm);
        let square = v * v;
        total = total + square;
        *to = Complex::new(square, T::ZERO) * turn(angle * real::<T>(j) * b);
    }
    fft(input, Direction::Forward, Norm::Backward, spectrum, work)?;
    for (k, to) in std_out.iter_mut().enumerate() {
        let q = k + offset;
        let v = spectrum
            .get((2 * q) % length)
            .copied()
            .unwrap_or(Complex::ZERO)
            * turn(angle * a * (real::<T>(q) + b));
        let sum = if is_sine(kind) {
            total - v.re
        } else {
            total + v.re
        };
        let sum = if sum > T::ZERO { sum } else { T::ZERO };
        *to = (T::from_f64(2.0) * sum).sqrt() * scale(n, k, kind, norm);
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/{source.name}"]
mod forms;
pub use forms::*;
