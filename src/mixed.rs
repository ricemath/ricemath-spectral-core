//! A different transform on each axis of an N-d array, and batches of rows of unequal length.
//!
//! The array is a slice in C order: the last index is the fastest. A `shape` lists the length of
//! each axis, and `kinds` lists the transform of each axis.

use crate::dft::{check_std_dev, factor, no_nan, parts_of, real, unit, variances_of};
use crate::{
    Complex, ComplexVariance, Direction, Error, Float, Norm, RealKind, fft, fft_scratch_len, fft_u,
    real_scratch_len,
};

// Private copy of the real-transform core: it reads its input and writes its output through
// closures, so a mixed-axis line needs no real buffers (the crate has no allocation).
fn denominator(n: usize, kind: RealKind) -> usize {
    match kind {
        RealKind::Dct1 => n.saturating_sub(1),
        RealKind::Dst1 => n.saturating_add(1),
        _ => n,
    }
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

/// Checks the sample count and the Fourier length of a real transform of `n` samples.
fn check_real_length(n: usize, kind: RealKind) -> Result<(), Error> {
    if crate::cosine::extended(kind) {
        return Err(Error::InvalidInput {
            name: "kinds",
            reason: "cosine and sine types V to VIII are not supported on axes",
        });
    }
    let minimum = if kind == RealKind::Dct1 { 2 } else { 1 };
    if n < minimum {
        return Err(Error::Length {
            name: "shape",
            expected: minimum,
            found: n,
        });
    }
    let length = denominator(n, kind).checked_mul(2).ok_or(Error::Overflow {
        function: "real_transform",
    })?;
    if u32::try_from(length).is_err() {
        return Err(Error::InvalidInput {
            name: "shape",
            reason: "Fourier length must fit in 32 bits",
        });
    }
    Ok(())
}

/// The work of [`real_transform`] with the input read by `input(j)` and the output sent to
/// `output(k, value)`. The caller checks the length and the scratch.
fn real_with<T: Float>(
    n: usize,
    kind: RealKind,
    norm: Norm,
    input_at: impl Fn(usize) -> T,
    mut output: impl FnMut(usize, T),
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let length = 2 * denominator(n, kind);
    let (input, rest) = scratch.split_at_mut_checked(length).ok_or(Error::Length {
        name: "scratch",
        expected: real_scratch_len(n, kind),
        found: 0,
    })?;
    let (spectrum, work) = rest.split_at_mut_checked(length).ok_or(Error::Length {
        name: "scratch",
        expected: real_scratch_len(n, kind),
        found: 0,
    })?;
    let (a, b, offset) = offsets::<T>(kind);
    let angle = T::from_f64(core::f64::consts::PI) / real(denominator(n, kind));
    input.fill(Complex::ZERO);
    for (j, to) in input.iter_mut().take(n).enumerate() {
        let c = input_at(j) * weight(n, j, kind, norm);
        *to = Complex::new(c, T::ZERO) * turn(angle * real::<T>(j) * b);
    }
    fft(input, Direction::Forward, Norm::Backward, spectrum, work)?;
    for k in 0..n {
        let q = k + offset;
        let v = spectrum.get(q).copied().unwrap_or(Complex::ZERO)
            * turn(angle * a * (real::<T>(q) + b));
        output(
            k,
            T::from_f64(2.0) * if is_sine(kind) { -v.im } else { v.re } * scale(n, k, kind, norm),
        );
    }
    Ok(())
}

/// The transform along one axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AxisKind {
    /// No transform: the axis stays as it is.
    None,
    /// The complex Fourier transform in the given direction.
    Fourier(Direction),
    /// A cosine or sine transform. The real and the imaginary part go through it one by one.
    Real(RealKind),
}

/// Checks `shape` and `kinds`; gives the number of items of the array.
fn check_layout(shape: &[usize], kinds: &[AxisKind]) -> Result<usize, Error> {
    if shape.len() != kinds.len() {
        return Err(Error::Length {
            name: "kinds",
            expected: shape.len(),
            found: kinds.len(),
        });
    }
    let mut total = 1_usize;
    for (&n, kind) in shape.iter().zip(kinds) {
        if n == 0 || u32::try_from(n).is_err() {
            return Err(Error::InvalidInput {
                name: "shape",
                reason: "each length must be from 1 to 2^32 - 1",
            });
        }
        if let AxisKind::Real(k) = kind {
            check_real_length(n, *k)?;
        }
        total = total
            .checked_mul(n)
            .ok_or(Error::Overflow { function: "shape" })?;
    }
    Ok(total)
}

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

/// The work of one line of an axis, without the lines.
fn work_len(n: usize, kind: AxisKind) -> usize {
    match kind {
        AxisKind::None => 0,
        AxisKind::Fourier(_) => fft_scratch_len(n),
        AxisKind::Real(k) => real_scratch_len(n, k),
    }
}

/// The length of the `scratch` slice that [`transform_axes`] and [`transform_axes_u`] need: four
/// lines and the work of one line, for the axis that needs the most. An axis with no transform
/// needs nothing. A `kinds` list of the wrong length counts the axes that it has. The value
/// saturates at `usize::MAX`.
///
/// # How it fits
///
/// Call it before [`transform_axes`](crate::transform_axes) or [`transform_axes_u`](crate::transform_axes_u), and make a `scratch` slice of that length. It uses [`fft_scratch_len`](crate::fft_scratch_len) and [`real_scratch_len`](crate::real_scratch_len).
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{AxisKind, Direction, transform_axes_scratch_len};
/// let kinds = [AxisKind::None, AxisKind::Fourier(Direction::Forward)];
/// assert!(transform_axes_scratch_len(&[3, 4], &kinds) >= 16);
/// ```
///
/// # References
///
/// method in `docs/methods/mixed.md#transform_axes_scratch_len`
#[must_use]
pub fn transform_axes_scratch_len(shape: &[usize], kinds: &[AxisKind]) -> usize {
    shape
        .iter()
        .zip(kinds)
        .filter(|(_, k)| **k != AxisKind::None)
        .map(|(&n, &k)| n.saturating_mul(4).saturating_add(work_len(n, k)))
        .max()
        .unwrap_or(0)
}

/// The distance in items between two neighbours along `axis`.
fn stride(shape: &[usize], axis: usize) -> usize {
    shape.iter().skip(axis + 1).product()
}

/// Transforms each line along each axis of `data`.
fn along<T: Float>(
    data: &mut [Complex<T>],
    shape: &[usize],
    kinds: &[AxisKind],
    norm: Norm,
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let short = Error::Length {
        name: "scratch",
        expected: transform_axes_scratch_len(shape, kinds),
        found: scratch.len(),
    };
    for (axis, (&n, &kind)) in shape.iter().zip(kinds).enumerate() {
        if kind == AxisKind::None {
            continue;
        }
        let step = stride(shape, axis);
        let (line, rest) = scratch.split_at_mut_checked(n).ok_or(short)?;
        let (result, rest) = rest.split_at_mut_checked(n).ok_or(short)?;
        let (_, work) = rest.split_at_mut_checked(2 * n).ok_or(short)?;
        for start in 0..data.len() {
            if (start / step) % n != 0 {
                continue;
            }
            for (i, slot) in line.iter_mut().enumerate() {
                *slot = data.get(start + i * step).copied().unwrap_or(Complex::ZERO);
            }
            match kind {
                AxisKind::None => {}
                AxisKind::Fourier(direction) => fft(line, direction, norm, result, work)?,
                AxisKind::Real(k) => {
                    real_with(
                        n,
                        k,
                        norm,
                        |j| line.get(j).map_or(T::ZERO, |c| c.re),
                        |i, v| {
                            if let Some(r) = result.get_mut(i) {
                                r.re = v;
                            }
                        },
                        work,
                    )?;
                    real_with(
                        n,
                        k,
                        norm,
                        |j| line.get(j).map_or(T::ZERO, |c| c.im),
                        |i, v| {
                            if let Some(r) = result.get_mut(i) {
                                r.im = v;
                            }
                        },
                        work,
                    )?;
                }
            }
            for (i, v) in result.iter().enumerate() {
                if let Some(to) = data.get_mut(start + i * step) {
                    *to = *v;
                }
            }
        }
    }
    Ok(())
}

/// Applies a different transform on each axis of an array: a Fourier transform on one axis, a cosine transform on another, none on a third.
///
/// A different transform along each axis of an N-d array.
///
/// `kinds` has one item for each axis of `shape`. A Fourier axis uses [`fft`] with `norm` and the
/// length of that axis; a real axis uses [`real_transform`](crate::real_transform) with `norm`,
/// on the real and on the imaginary part one by one; `None` leaves the axis as it is. The axes
/// go in index order. Example: a jet image with shape `[phi, eta]` and kinds
/// `[Fourier(Forward), Real(Dct2)]`.
///
/// The work is the sum over the axes of the number of items times `log n` of the axis length.
/// `scratch` has at least [`transform_axes_scratch_len`] items.
///
/// # Errors
/// [`Error::InvalidInput`] naming `shape` when a length is 0 or above `2^32 - 1` or a Fourier
/// length is too long, naming `x` when a value is not finite; [`Error::Length`] naming `kinds`
/// when its length differs from `shape`, naming `shape` when DCT-I has fewer than two samples,
/// naming `x` or `out` when it does not have the items of the shape, and naming `scratch` when it
/// is short; [`Error::Overflow`] when the shape has too many items. Each error from these rules
/// leaves `out` unchanged.
///
/// # How it fits
///
/// With the same Fourier transform on every axis it matches [`fftn`](crate::fftn). A real axis uses [`real_transform`](crate::real_transform), and a Fourier axis uses [`fft`](crate::fft). [`AxisKind`](crate::AxisKind) names the choices. [`transform_axes_u`](crate::transform_axes_u) adds uncertainties.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{
///     AxisKind, Complex, Direction, Norm, RealKind, transform_axes, transform_axes_scratch_len,
/// };
/// let x = [1.0, 2.0, 3.0, 4.0].map(|v| Complex::new(v, 0.0));
/// let kinds = [AxisKind::Fourier(Direction::Forward), AxisKind::Real(RealKind::Dct2)];
/// let mut out = [Complex::ZERO; 4];
/// let mut scratch = vec![Complex::ZERO; transform_axes_scratch_len(&[2, 2], &kinds)];
/// transform_axes(&x, &[2, 2], &kinds, Norm::Backward, &mut out, &mut scratch)?;
/// assert_eq!(out[0].re, 20.0);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// method in `docs/methods/mixed.md#transform_axes`
/// in the gap list: no source named
/// the method section is not a full derivation
pub fn transform_axes<T: Float>(
    x: &[Complex<T>],
    shape: &[usize],
    kinds: &[AxisKind],
    norm: Norm,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let total = check_layout(shape, kinds)?;
    exact("x", total, x.len())?;
    exact("out", total, out.len())?;
    let expected = transform_axes_scratch_len(shape, kinds);
    if scratch.len() < expected {
        return Err(Error::Length {
            name: "scratch",
            expected,
            found: scratch.len(),
        });
    }
    if !x.iter().all(|v| v.re.is_finite() && v.im.is_finite()) {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        });
    }
    out.copy_from_slice(x);
    along(out, shape, kinds, norm, scratch)
}

/// Does the work of [`transform_axes`](crate::transform_axes) and also gives the variance of each result. Use it when the array has measurement errors.
///
/// `std_dev` has one item for each sample, or one item for all: the standard uncertainty of the
/// real part and of the imaginary part. The errors are independent. The transform is linear, so
/// `variance` is exact. The kernel is the product of the kernels of the axes, so its squares are
/// products too: with `S` the sum of the variances of the two parts and `D` their difference, the
/// axes go one after the other, `S` through the squared moduli of the kernel and `D` through the
/// squared kernel. Each squared kernel is taken directly from the sum, not by a fast method.
/// The cost is, for each axis of length `n`, `n` times the items for a Fourier axis, and
/// `n log n` times the items for a real axis. `out` has the same bits as the result of
/// [`transform_axes`].
///
/// # Errors
/// The errors of [`transform_axes`], and an error that names `std_dev` when its length is wrong
/// or a value is negative or not finite, and one that names `variance` for a wrong length. The
/// outputs are then unchanged.
///
/// # How it fits
///
/// [`transform_axes`](crate::transform_axes) gives the same values without variances. [`fftn_u`](crate::fftn_u) is the case with a Fourier transform on each axis. The method is the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) of a linear map.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{
///     AxisKind, Complex, ComplexVariance, Direction, Norm, transform_axes_scratch_len,
///     transform_axes_u,
/// };
/// let x = [1.0, 2.0, 3.0, 4.0].map(|v| Complex::new(v, 0.0));
/// let kinds = [AxisKind::Fourier(Direction::Forward), AxisKind::None];
/// let (mut out, mut var) = ([Complex::ZERO; 4], [ComplexVariance::ZERO; 4]);
/// let mut scratch = vec![Complex::ZERO; transform_axes_scratch_len(&[2, 2], &kinds)];
/// transform_axes_u(&x, &[Complex::new(1.0, 0.0)], &[2, 2], &kinds, Norm::Backward,
///     &mut out, &mut var, &mut scratch)?;
/// assert_eq!(var[0].re, 2.0);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// same as `transform_axes`
/// in the gap list: same-as `transform_axes`, which is not complete
pub fn transform_axes_u<T: Float>(
    x: &[Complex<T>],
    std_dev: &[Complex<T>],
    shape: &[usize],
    kinds: &[AxisKind],
    norm: Norm,
    out: &mut [Complex<T>],
    variance: &mut [ComplexVariance<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let total = check_layout(shape, kinds)?;
    exact("x", total, x.len())?;
    exact("out", total, out.len())?;
    check_std_dev("std_dev", std_dev, total, |s| [s.re, s.im])?;
    exact("variance", total, variance.len())?;
    let expected = transform_axes_scratch_len(shape, kinds);
    if scratch.len() < expected {
        return Err(Error::Length {
            name: "scratch",
            expected,
            found: scratch.len(),
        });
    }
    if !x.iter().all(|v| v.re.is_finite() && v.im.is_finite()) {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        });
    }
    // The three fields hold S, Re D and Im D until the end.
    for (j, v) in variance.iter_mut().enumerate() {
        let s = std_dev
            .get(j)
            .or_else(|| std_dev.first())
            .copied()
            .unwrap_or(Complex::ZERO);
        let (p, q) = (s.re * s.re, s.im * s.im);
        *v = ComplexVariance {
            re: p + q,
            im: p - q,
            covariance: T::ZERO,
        };
    }
    squares_along(variance, shape, kinds, norm, scratch)?;
    let half = T::from_f64(0.5);
    let part = |v: T| if v > T::ZERO { v * half } else { T::ZERO };
    for v in variance.iter_mut() {
        *v = ComplexVariance {
            re: part(v.re + v.im),
            im: part(v.re - v.im),
            covariance: v.covariance * half,
        };
    }
    transform_axes(x, shape, kinds, norm, out, scratch)?;
    no_nan(
        "transform_axes_u",
        variances_of(variance).chain(parts_of(out)),
    )
}

/// Adds the square of the Fourier kernel column `j` times `s` and `d` to the outputs.
fn fourier_square<T: Float>(
    j: usize,
    n: usize,
    (direction, norm): (Direction, Norm),
    s: T,
    d: Complex<T>,
    (s_out, d_out): (&mut [Complex<T>], &mut [Complex<T>]),
) {
    let f = factor::<T>(n, direction, norm);
    let f2 = f * f;
    for k in 0..n {
        let product = u64::try_from(j)
            .unwrap_or(0)
            .wrapping_mul(u64::try_from(k).unwrap_or(0));
        let m = usize::try_from(product % u64::try_from(n).unwrap_or(1)).unwrap_or(0);
        let w = unit::<T>((m + m) % n, n, direction);
        if let (Some(a), Some(b)) = (s_out.get_mut(k), d_out.get_mut(k)) {
            a.re = a.re + f2 * s;
            *b = *b + w * d * Complex::new(f2, T::ZERO);
        }
    }
}

/// Sends `S` and `D` through the squares of the kernel of each axis.
fn squares_along<T: Float>(
    data: &mut [ComplexVariance<T>],
    shape: &[usize],
    kinds: &[AxisKind],
    norm: Norm,
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let short = Error::Length {
        name: "scratch",
        expected: transform_axes_scratch_len(shape, kinds),
        found: scratch.len(),
    };
    for (axis, (&n, &kind)) in shape.iter().zip(kinds).enumerate() {
        if kind == AxisKind::None {
            continue;
        }
        let step = stride(shape, axis);
        let (s_in, rest) = scratch.split_at_mut_checked(n).ok_or(short)?;
        let (d_in, rest) = rest.split_at_mut_checked(n).ok_or(short)?;
        let (s_out, rest) = rest.split_at_mut_checked(n).ok_or(short)?;
        let (d_out, work) = rest.split_at_mut_checked(n).ok_or(short)?;
        for start in 0..data.len() {
            if (start / step) % n != 0 {
                continue;
            }
            for i in 0..n {
                let v = data
                    .get(start + i * step)
                    .copied()
                    .unwrap_or(ComplexVariance::ZERO);
                if let (Some(a), Some(b)) = (s_in.get_mut(i), d_in.get_mut(i)) {
                    *a = Complex::new(v.re, T::ZERO);
                    *b = Complex::new(v.im, v.covariance);
                }
            }
            s_out.fill(Complex::ZERO);
            d_out.fill(Complex::ZERO);
            for j in 0..n {
                let s = s_in.get(j).map_or(T::ZERO, |c| c.re);
                let d = d_in.get(j).copied().unwrap_or(Complex::ZERO);
                match kind {
                    AxisKind::None => {}
                    AxisKind::Fourier(direction) => {
                        fourier_square(j, n, (direction, norm), s, d, (s_out, d_out));
                    }
                    AxisKind::Real(k) => {
                        real_with(
                            n,
                            k,
                            norm,
                            |i| if i == j { T::ONE } else { T::ZERO },
                            |i, v| {
                                let square = v * v;
                                if let (Some(a), Some(b)) = (s_out.get_mut(i), d_out.get_mut(i)) {
                                    a.re = a.re + square * s;
                                    *b = *b + Complex::new(square * d.re, square * d.im);
                                }
                            },
                            work,
                        )?;
                    }
                }
            }
            for i in 0..n {
                if let (Some(to), Some(a), Some(b)) =
                    (data.get_mut(start + i * step), s_out.get(i), d_out.get(i))
                {
                    *to = ComplexVariance {
                        re: a.re,
                        im: b.re,
                        covariance: b.im,
                    };
                }
            }
        }
    }
    Ok(())
}

/// Checks `offsets` against the length of the data; gives the longest row.
fn check_offsets(offsets: &[usize], total: usize) -> Result<usize, Error> {
    let bad = |reason: &'static str| Error::InvalidInput {
        name: "offsets",
        reason,
    };
    if offsets.first() != Some(&0) {
        return Err(bad("must start with 0"));
    }
    if offsets.last() != Some(&total) {
        return Err(bad("the last offset must be the length of x"));
    }
    let mut longest = 0_usize;
    for w in offsets.windows(2) {
        let (a, b) = (
            w.first().copied().unwrap_or(0),
            w.get(1).copied().unwrap_or(0),
        );
        if b < a {
            return Err(bad("must not fall"));
        }
        if u32::try_from(b - a).is_err() {
            return Err(bad("a row is longer than 2^32 - 1"));
        }
        longest = longest.max(b - a);
    }
    Ok(longest)
}

/// The length of the `scratch` slice that [`fft_batch`] and [`fft_batch_u`] need: the scratch of
/// the longest row. It saturates at `usize::MAX`; a falling list counts the rows that it has.
///
/// # How it fits
///
/// Call it before [`fft_batch`](crate::fft_batch) or [`fft_batch_u`](crate::fft_batch_u), and make a `scratch` slice of that length. It is [`fft_scratch_len`](crate::fft_scratch_len) of the longest row.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{fft_batch_scratch_len, fft_scratch_len};
/// assert_eq!(fft_batch_scratch_len(&[0, 2, 7]), fft_scratch_len(5));
/// ```
///
/// # References
///
/// method in `docs/methods/mixed.md#fft_batch_scratch_len`
#[must_use]
pub fn fft_batch_scratch_len(offsets: &[usize]) -> usize {
    offsets
        .windows(2)
        .map(|w| {
            let n = w
                .get(1)
                .copied()
                .unwrap_or(0)
                .saturating_sub(w.first().copied().unwrap_or(0));
            if n == 0 { 0 } else { fft_scratch_len(n) }
        })
        .max()
        .unwrap_or(0)
}

fn row<'a, S>(x: &'a [S], offsets: &[usize], i: usize) -> &'a [S] {
    let a = offsets.get(i).copied().unwrap_or(0);
    let b = offsets.get(i + 1).copied().unwrap_or(0);
    x.get(a..b).unwrap_or(&[])
}

/// Transforms many rows of unequal length in one call. Each row gets its own Fourier transform.
///
/// The Fourier transform of each row of a batch of rows of unequal length.
///
/// Row `i` is `x[offsets[i]..offsets[i + 1]]`. The offsets start at 0, do not fall, and end at the
/// length of `x`. An empty row gives an empty row. Each row has the bits of [`fft`] on that row
/// alone, with its own length for `norm`.
///
/// # Errors
/// [`Error::InvalidInput`] naming `offsets` when they break the rules above or a row is longer
/// than `2^32 - 1`, naming `x` when a value is not finite; [`Error::Length`] naming `out` when its
/// length is not the one of `x`, and naming `scratch` when it has fewer than
/// [`fft_batch_scratch_len`] items. `out` is then unchanged.
///
/// # How it fits
///
/// Each row has the result of [`fft`](crate::fft) on that row alone. For rows of equal length in an array, [`fftn`](crate::fftn) is the usual choice. [`fft_batch_u`](crate::fft_batch_u) adds uncertainties.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{
///     Complex, Direction, Norm, fft_batch, fft_batch_scratch_len,
/// };
/// let x = [1.0, 2.0, 3.0].map(|v| Complex::new(v, 0.0));
/// let offsets = [0, 2, 2, 3];
/// let mut out = [Complex::ZERO; 3];
/// let mut scratch = vec![Complex::ZERO; fft_batch_scratch_len(&offsets)];
/// fft_batch(&x, &offsets, Direction::Forward, Norm::Backward, &mut out, &mut scratch)?;
/// assert_eq!((out[0].re, out[1].re, out[2].re), (3.0, -1.0, 3.0));
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// method in `docs/methods/mixed.md#fft_batch`
/// in the gap list: no source named
/// the method section is not a full derivation
pub fn fft_batch<T: Float>(
    x: &[Complex<T>],
    offsets: &[usize],
    direction: Direction,
    norm: Norm,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let longest = check_offsets(offsets, x.len())?;
    exact("out", x.len(), out.len())?;
    let expected = if longest == 0 {
        0
    } else {
        fft_batch_scratch_len(offsets)
    };
    if scratch.len() < expected {
        return Err(Error::Length {
            name: "scratch",
            expected,
            found: scratch.len(),
        });
    }
    if !x.iter().all(|v| v.re.is_finite() && v.im.is_finite()) {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        });
    }
    for i in 0..offsets.len().saturating_sub(1) {
        let a = offsets.get(i).copied().unwrap_or(0);
        let r = row(x, offsets, i);
        if r.is_empty() {
            continue;
        }
        if let Some(o) = out.get_mut(a..a + r.len()) {
            fft(r, direction, norm, o, scratch)?;
        }
    }
    Ok(())
}

/// Does the work of [`fft_batch`](crate::fft_batch) and also gives the variance of each result. Use it when the samples have measurement errors.
///
/// `std_dev` has one item for each sample, or one item for all. Each row has the result of
/// [`fft_u`] on that row alone. The errors are independent. The values have the same bits as
/// [`fft_batch`].
///
/// # Errors
/// The errors of [`fft_batch`], an error that names `std_dev` when its length is wrong or a value
/// is negative or not finite, and one that names `variance` for a wrong length.
///
/// # How it fits
///
/// Each row has the result of [`fft_u`](crate::fft_u) on that row alone. [`fft_batch`](crate::fft_batch) gives the same values without variances.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{
///     Complex, ComplexVariance, Direction, Norm, fft_batch_scratch_len, fft_batch_u,
/// };
/// let x = [1.0, 2.0].map(|v| Complex::new(v, 0.0));
/// let offsets = [0, 2];
/// let (mut out, mut var) = ([Complex::ZERO; 2], [ComplexVariance::ZERO; 2]);
/// let mut scratch = vec![Complex::ZERO; fft_batch_scratch_len(&offsets)];
/// fft_batch_u(&x, &[Complex::new(1.0, 0.0)], &offsets, Direction::Forward, Norm::Backward,
///     &mut out, &mut var, &mut scratch)?;
/// assert_eq!(var[0].re, 2.0);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// same as `fft_batch`
/// in the gap list: same-as `fft_batch`, which is not complete
pub fn fft_batch_u<T: Float>(
    x: &[Complex<T>],
    std_dev: &[Complex<T>],
    offsets: &[usize],
    direction: Direction,
    norm: Norm,
    out: &mut [Complex<T>],
    variance: &mut [ComplexVariance<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let longest = check_offsets(offsets, x.len())?;
    exact("out", x.len(), out.len())?;
    check_std_dev("std_dev", std_dev, x.len(), |s| [s.re, s.im])?;
    exact("variance", x.len(), variance.len())?;
    let expected = if longest == 0 {
        0
    } else {
        fft_batch_scratch_len(offsets)
    };
    if scratch.len() < expected {
        return Err(Error::Length {
            name: "scratch",
            expected,
            found: scratch.len(),
        });
    }
    if !x.iter().all(|v| v.re.is_finite() && v.im.is_finite()) {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        });
    }
    for i in 0..offsets.len().saturating_sub(1) {
        let a = offsets.get(i).copied().unwrap_or(0);
        let r = row(x, offsets, i);
        if r.is_empty() {
            continue;
        }
        let s = if std_dev.len() == 1 {
            std_dev
        } else {
            row(std_dev, offsets, i)
        };
        if let (Some(o), Some(v)) = (
            out.get_mut(a..a + r.len()),
            variance.get_mut(a..a + r.len()),
        ) {
            fft_u(r, s, direction, norm, o, v, scratch)?;
        }
    }
    Ok(())
}
