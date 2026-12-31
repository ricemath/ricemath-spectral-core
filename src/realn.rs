//! Real Fourier transforms along several axes of an array: `rfftn` and `irfftn`.

use crate::dft::{check_std_dev, factor, no_nan, parts_of, unit, variances_of};
use crate::{
    Complex, ComplexVariance, Direction, Error, Float, Norm, fft, fft_scratch_len, fftn_scratch_len,
};

/// The sizes of an array and of its half spectrum.
struct Layout {
    /// Items of the real array.
    total: usize,
    /// Items of the half spectrum.
    half: usize,
    /// The real axis.
    last: usize,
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

fn finite(ok: bool) -> Result<(), Error> {
    if ok {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        })
    }
}

fn check_scratch(expected: usize, found: usize) -> Result<(), Error> {
    if found >= expected {
        Ok(())
    } else {
        Err(Error::Length {
            name: "scratch",
            expected,
            found,
        })
    }
}

/// Checks `shape` and `axes`; the last of `axes` is the real axis.
fn layout(shape: &[usize], axes: &[usize]) -> Result<Layout, Error> {
    let mut total = 1_usize;
    for &n in shape {
        if n == 0 || u32::try_from(n).is_err() {
            return Err(Error::InvalidInput {
                name: "shape",
                reason: "each length must be from 1 to 2^32 - 1",
            });
        }
        total = total
            .checked_mul(n)
            .ok_or(Error::Overflow { function: "shape" })?;
    }
    let Some(&last) = axes.last() else {
        return Err(Error::InvalidInput {
            name: "axes",
            reason: "at least one axis is needed",
        });
    };
    for (i, &a) in axes.iter().enumerate() {
        if a >= shape.len() {
            return Err(Error::InvalidInput {
                name: "axes",
                reason: "an axis is not in the shape",
            });
        }
        if axes.iter().take(i).any(|&b| b == a) {
            return Err(Error::InvalidInput {
                name: "axes",
                reason: "an axis occurs two times",
            });
        }
    }
    let n = shape.get(last).copied().unwrap_or(1);
    Ok(Layout {
        total,
        half: total / n * (n / 2 + 1),
        last,
    })
}

/// The length of one axis in the real array, or in the half spectrum when `half` is true.
fn len_of(shape: &[usize], lay: &Layout, axis: usize, half: bool) -> usize {
    let n = shape.get(axis).copied().unwrap_or(1);
    if half && axis == lay.last {
        n / 2 + 1
    } else {
        n
    }
}

/// The distance in items between two neighbours along `axis`.
fn step_of(shape: &[usize], lay: &Layout, axis: usize, half: bool) -> usize {
    (axis + 1..shape.len())
        .map(|a| len_of(shape, lay, a, half))
        .product()
}

/// The length of the `scratch` slice that [`rfftn`] and [`rfftn_u`] need: two lines and the
/// scratch of one line, for the longest of `axes`. The value saturates at `usize::MAX`.
///
/// # How it fits
///
/// Call it before [`rfftn`](crate::rfftn) or [`rfftn_u`](crate::rfftn_u), and make a `scratch` slice of that length. It is the same as [`fftn_scratch_len`](crate::fftn_scratch_len).
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{fftn_scratch_len, rfftn_scratch_len};
/// assert_eq!(rfftn_scratch_len(&[3, 4], &[0, 1]), fftn_scratch_len(&[3, 4], &[0, 1]));
/// ```
///
/// # References
///
/// method in `docs/methods/realn.md#rfftn_scratch_len`
#[must_use]
pub fn rfftn_scratch_len(shape: &[usize], axes: &[usize]) -> usize {
    fftn_scratch_len(shape, axes)
}

/// The length of the `scratch` slice that [`irfftn`] and [`irfftn_u`] need: a copy of the half
/// spectrum, and the scratch of [`rfftn_scratch_len`]. `shape` is the shape of the real result.
/// The value saturates at `usize::MAX`.
///
/// # How it fits
///
/// Call it before [`irfftn`](crate::irfftn) or [`irfftn_u`](crate::irfftn_u), and make a `scratch` slice of that length. The slice also serves [`rfftn`](crate::rfftn).
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{fftn_scratch_len, irfftn_scratch_len};
/// assert_eq!(irfftn_scratch_len(&[3, 4], &[0, 1]), 9 + fftn_scratch_len(&[3, 4], &[0, 1]));
/// ```
///
/// # References
///
/// method in `docs/methods/realn.md#irfftn_scratch_len`
#[must_use]
pub fn irfftn_scratch_len(shape: &[usize], axes: &[usize]) -> usize {
    let copy = match axes.last() {
        Some(&last) if last < shape.len() => shape
            .iter()
            .enumerate()
            .map(|(a, &n)| if a == last { n / 2 + 1 } else { n })
            .fold(1_usize, usize::saturating_mul),
        _ => 0,
    };
    copy.saturating_add(fftn_scratch_len(shape, axes))
}

/// Transforms each line of `data` along an axis of length `n` with distance `step`.
fn pass<T: Float>(
    data: &mut [Complex<T>],
    (n, step): (usize, usize),
    direction: Direction,
    norm: Norm,
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let found = scratch.len();
    let short = || Error::Length {
        name: "scratch",
        expected: n.saturating_mul(2).saturating_add(fft_scratch_len(n)),
        found,
    };
    let (line, rest) = scratch.split_at_mut_checked(n).ok_or_else(short)?;
    let (result, work) = rest.split_at_mut_checked(n).ok_or_else(short)?;
    for start in 0..data.len() {
        if (start / step) % n != 0 {
            continue;
        }
        for (i, slot) in line.iter_mut().enumerate() {
            *slot = data.get(start + i * step).copied().unwrap_or(Complex::ZERO);
        }
        fft(line, direction, norm, result, work)?;
        for (i, v) in result.iter().enumerate() {
            if let Some(to) = data.get_mut(start + i * step) {
                *to = *v;
            }
        }
    }
    Ok(())
}

/// Applies the Fourier transform along several axes of a real array, and gives only the half of the spectrum that is not redundant.
///
/// The real Fourier transform along each of `axes`, as numpy `rfftn` with `axes`. `shape` gives
/// the length of each axis, and `x` holds the real items in C order. The last of `axes` is the
/// real axis: its length `n` becomes `n / 2 + 1` in the result, and the other axes keep their
/// length. `out` holds the result in C order. Each axis is scaled by `norm` with its own length.
/// The values are those of [`fftn`](crate::fftn) on the same data as complex numbers, on the bins
/// with index up to `n / 2` on the real axis.
///
/// `scratch` has at least [`rfftn_scratch_len`] items.
///
/// # Errors
/// [`Error::InvalidInput`] naming `shape` when a length is 0 or above `2^32 - 1`, naming `axes`
/// when it is empty, an axis occurs two times or is not in the shape, and naming `x` when a value
/// is not finite; [`Error::Overflow`] when the shape has too many items; [`Error::Length`] when
/// `x` or `out` does not have the items of its shape, or when `scratch` is too short. Each of
/// these errors leaves `out` unchanged.
///
/// # How it fits
///
/// [`irfftn`](crate::irfftn) goes back. [`fftn`](crate::fftn) takes complex data and gives all bins. [`rfft`](crate::rfft) is the case of one axis. [`rfftn_u`](crate::rfftn_u) adds uncertainties.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{Complex, Norm, rfftn, rfftn_scratch_len};
/// let x = [1.0, 2.0, 3.0, 4.0];
/// let mut out = [Complex::ZERO; 4];
/// let mut scratch = vec![Complex::ZERO; rfftn_scratch_len(&[2, 2], &[0, 1])];
/// rfftn(&x, &[2, 2], &[0, 1], Norm::Backward, &mut out, &mut scratch)?;
/// assert_eq!(out[0].re, 10.0);
/// assert_eq!(out[1].re, -2.0);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// method in docs/methods/realn.md#rfftn
/// numpy-fft (not read, see-also)
/// in the gap list: only the numpy documentation, not read
pub fn rfftn<T: Float>(
    x: &[T],
    shape: &[usize],
    axes: &[usize],
    norm: Norm,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let lay = layout(shape, axes)?;
    exact("x", lay.total, x.len())?;
    exact("out", lay.half, out.len())?;
    check_scratch(rfftn_scratch_len(shape, axes), scratch.len())?;
    finite(x.iter().all(|v| v.is_finite()))?;
    let n = len_of(shape, &lay, lay.last, false);
    let m = n / 2 + 1;
    let step = step_of(shape, &lay, lay.last, false);
    let found = scratch.len();
    let short = || Error::Length {
        name: "scratch",
        expected: n.saturating_mul(2).saturating_add(fft_scratch_len(n)),
        found,
    };
    let (line, rest) = scratch.split_at_mut_checked(n).ok_or_else(short)?;
    let (result, work) = rest.split_at_mut_checked(n).ok_or_else(short)?;
    for start in 0..lay.total {
        if (start / step) % n != 0 {
            continue;
        }
        for (i, slot) in line.iter_mut().enumerate() {
            *slot = Complex::new(x.get(start + i * step).copied().unwrap_or(T::ZERO), T::ZERO);
        }
        fft(line, Direction::Forward, norm, result, work)?;
        let at = start / (step * n) * (step * m) + start % step;
        for (k, v) in result.iter().take(m).enumerate() {
            let edge = k == 0 || 2 * k == n;
            if let Some(to) = out.get_mut(at + k * step) {
                *to = Complex::new(v.re, if edge { T::ZERO } else { v.im });
            }
        }
    }
    for &axis in axes.iter().take(axes.len() - 1) {
        let sizes = (
            len_of(shape, &lay, axis, true),
            step_of(shape, &lay, axis, true),
        );
        pass(out, sizes, Direction::Forward, norm, scratch)?;
    }
    Ok(())
}

/// The scale of the axes in `axes` for `direction`.
fn scale<T: Float>(shape: &[usize], axes: &[usize], direction: Direction, norm: Norm) -> T {
    axes.iter().fold(T::ONE, |c, &a| {
        c * factor::<T>(shape.get(a).copied().unwrap_or(1), direction, norm)
    })
}

/// The product of the kernels of the axes at bin `k` and sample `j`, with each phase taken
/// `times` as often. `None` when `j` and `k` differ on an axis that is not transformed.
fn kernel<T: Float>(
    shape: &[usize],
    axes: &[usize],
    lay: &Layout,
    (k, j): (usize, usize),
    (direction, times): (Direction, usize),
) -> Option<Complex<T>> {
    let mut phase = Complex::new(T::ONE, T::ZERO);
    for d in 0..shape.len() {
        let n = len_of(shape, lay, d, false);
        let kd = k / step_of(shape, lay, d, true) % len_of(shape, lay, d, true);
        let jd = j / step_of(shape, lay, d, false) % n;
        if axes.contains(&d) {
            phase = phase * unit::<T>(times * kd * jd % n, n, direction);
        } else if kd != jd {
            return None;
        }
    }
    Some(phase)
}

/// Does the work of [`rfftn`](crate::rfftn) and also gives the variance of each result. Use it when the real array has measurement errors.
///
/// `std_dev` has one item for each sample, or one item for all: the standard uncertainty of the
/// sample. The errors are independent. The transform is linear, so `variance` is exact. With
/// `S` the sum of the squared uncertainties and `D` their sum weighted by the kernel at twice the
/// frequency, a bin has `re = (S + Re D) / 2`, `im = (S - Re D) / 2` and `covariance = Im D / 2`,
/// all scaled by the square of the factor of `norm`. Each sum is taken directly, so the work is
/// the number of bins times the number of samples. `out` has the same bits as the result of
/// [`rfftn`].
///
/// # Errors
/// The errors of [`rfftn`], and an error that names `std_dev` or `variance` when a length is
/// wrong or a value is negative or not finite. The outputs are then unchanged.
///
/// # How it fits
///
/// [`rfftn`](crate::rfftn) gives the same values without variances. [`rfft_u`](crate::rfft_u) is the case of one axis. [`fftn_u`](crate::fftn_u) is the form for complex data. The method is the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) of a linear map.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{Complex, ComplexVariance, Norm, rfftn_scratch_len, rfftn_u};
/// let x = [1.0, 2.0, 3.0, 4.0];
/// let (mut out, mut var) = ([Complex::ZERO; 4], [ComplexVariance::ZERO; 4]);
/// let mut scratch = vec![Complex::ZERO; rfftn_scratch_len(&[2, 2], &[0, 1])];
/// rfftn_u(&x, &[0.5], &[2, 2], &[0, 1], Norm::Backward, &mut out, &mut var, &mut scratch)?;
/// assert_eq!(var[0].re, 1.0);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// same as `rfftn`
/// in the gap list: same-as rfftn, which is not complete
pub fn rfftn_u<T: Float>(
    x: &[T],
    std_dev: &[T],
    shape: &[usize],
    axes: &[usize],
    norm: Norm,
    out: &mut [Complex<T>],
    variance: &mut [ComplexVariance<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let lay = layout(shape, axes)?;
    exact("x", lay.total, x.len())?;
    exact("out", lay.half, out.len())?;
    check_std_dev("std_dev", std_dev, lay.total, |s| [s, s])?;
    exact("variance", lay.half, variance.len())?;
    check_scratch(rfftn_scratch_len(shape, axes), scratch.len())?;
    finite(x.iter().all(|v| v.is_finite()))?;
    let c = scale::<T>(shape, axes, Direction::Forward, norm);
    let (half, square) = (T::from_f64(0.5), c * c);
    let part = |v: T| {
        if v > T::ZERO {
            v * square * half
        } else {
            T::ZERO
        }
    };
    for (k, to) in variance.iter_mut().enumerate() {
        let (mut s, mut d) = (T::ZERO, Complex::ZERO);
        for j in 0..lay.total {
            let Some(twice) = kernel::<T>(shape, axes, &lay, (k, j), (Direction::Forward, 2))
            else {
                continue;
            };
            let sd = std_dev.get(j).or_else(|| std_dev.first()).copied();
            let w = sd.map_or(T::ZERO, |v| v * v);
            s = s + w;
            d = d + twice * Complex::new(w, T::ZERO);
        }
        *to = ComplexVariance {
            re: part(s + d.re),
            im: part(s - d.re),
            covariance: d.im * half * square,
        };
    }
    rfftn(x, shape, axes, norm, out, scratch)?;
    no_nan("rfftn_u", variances_of(variance).chain(parts_of(out)))
}

/// Goes back from the half spectrum of [`rfftn`](crate::rfftn) to the real array.
///
/// The inverse real transform along each of `axes`, as numpy `irfftn` with `s` and `axes`.
/// `shape` is the shape of the real result `out`; the last axis in `axes` is the real axis, and
/// the half spectrum `x` has the length `n / 2 + 1` there, with the same lengths on the other
/// axes. For the real axis the imaginary part of the bins 0 and `n / 2` (even `n`) is not used.
/// With the same `norm` in both calls it undoes [`rfftn`] for odd and even `n`.
///
/// `scratch` has at least [`irfftn_scratch_len`] items.
///
/// # Errors
/// [`Error::InvalidInput`] naming `shape` when a length is 0 or above `2^32 - 1`, naming `axes`
/// when it is empty, an axis occurs two times or is not in the shape, and naming `x` when a value
/// is not finite; [`Error::Overflow`] when the shape has too many items; [`Error::Length`] when
/// `x` does not have the items of the half spectrum, `out` does not have those of `shape`, or
/// `scratch` is too short. Each of these errors leaves `out` unchanged.
///
/// # How it fits
///
/// [`rfftn`](crate::rfftn) is the forward function. [`irfft`](crate::irfft) is the case of one axis. [`irfftn_u`](crate::irfftn_u) adds uncertainties.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{Complex, Norm, irfftn, irfftn_scratch_len, rfftn};
/// let x = [1.0, 2.0, 3.0, 4.0];
/// let mut bins = [Complex::ZERO; 4];
/// let mut scratch = vec![Complex::ZERO; irfftn_scratch_len(&[2, 2], &[0, 1])];
/// rfftn(&x, &[2, 2], &[0, 1], Norm::Backward, &mut bins, &mut scratch)?;
/// let mut back = [0.0; 4];
/// irfftn(&bins, &[2, 2], &[0, 1], Norm::Backward, &mut back, &mut scratch)?;
/// assert_eq!(back, x);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// method in docs/methods/realn.md#irfftn
/// numpy-fft (not read, see-also)
/// in the gap list: only the numpy documentation, not read
pub fn irfftn<T: Float>(
    x: &[Complex<T>],
    shape: &[usize],
    axes: &[usize],
    norm: Norm,
    out: &mut [T],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let lay = layout(shape, axes)?;
    exact("x", lay.half, x.len())?;
    exact("out", lay.total, out.len())?;
    let expected = irfftn_scratch_len(shape, axes);
    check_scratch(expected, scratch.len())?;
    finite(x.iter().all(|v| v.re.is_finite() && v.im.is_finite()))?;
    let found = scratch.len();
    let short = || Error::Length {
        name: "scratch",
        expected,
        found,
    };
    let (copy, rest) = scratch.split_at_mut_checked(lay.half).ok_or_else(short)?;
    copy.copy_from_slice(x);
    for &axis in axes.iter().take(axes.len() - 1) {
        let sizes = (
            len_of(shape, &lay, axis, true),
            step_of(shape, &lay, axis, true),
        );
        pass(copy, sizes, Direction::Inverse, norm, rest)?;
    }
    let n = len_of(shape, &lay, lay.last, false);
    let m = n / 2 + 1;
    let step = step_of(shape, &lay, lay.last, false);
    let (line, rest) = rest.split_at_mut_checked(n).ok_or_else(short)?;
    let (result, work) = rest.split_at_mut_checked(n).ok_or_else(short)?;
    for start in 0..lay.half {
        if (start / step) % m != 0 {
            continue;
        }
        for (i, slot) in line.iter_mut().enumerate() {
            let (k, flip) = if 2 * i > n { (n - i, true) } else { (i, false) };
            let v = copy.get(start + k * step).copied().unwrap_or(Complex::ZERO);
            *slot = if k == 0 || 2 * k == n {
                Complex::new(v.re, T::ZERO)
            } else if flip {
                Complex::new(v.re, -v.im)
            } else {
                v
            };
        }
        fft(line, Direction::Inverse, norm, result, work)?;
        let at = start / (step * m) * (step * n) + start % step;
        for (i, v) in result.iter().enumerate() {
            if let Some(to) = out.get_mut(at + i * step) {
                *to = v.re;
            }
        }
    }
    Ok(())
}

/// Does the work of [`irfftn`](crate::irfftn) and also gives the standard uncertainty of each sample. Use it when the bins have errors.
///
/// `std_dev` has one item for each bin of the half spectrum, or one item for all: the standard
/// uncertainty of the real part and of the imaginary part. The errors are independent. The
/// transform is linear, so `out_std_dev` is exact. A bin of the real axis that is not 0 or `n / 2`
/// stands for itself and for its mirror, so its weight is 2; the other bins have weight 1 and only
/// their real part counts. The sums are taken directly: the work is the number of samples times
/// the number of bins. `out` has the same bits as the result of [`irfftn`].
///
/// # Errors
/// The errors of [`irfftn`], and an error that names `std_dev` or `out_std_dev` when a length is
/// wrong or a value is negative or not finite. The outputs are then unchanged.
///
/// # How it fits
///
/// [`irfftn`](crate::irfftn) gives the same samples without uncertainties. [`rfftn_u`](crate::rfftn_u) is the forward function. [`irfft_u`](crate::irfft_u) is the case of one axis. The method is the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) of a linear map.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{Complex, Norm, irfftn_scratch_len, irfftn_u};
/// let bins = [10.0, -2.0, -4.0, 0.0].map(|v| Complex::new(v, 0.0));
/// let (mut out, mut u) = ([0.0; 4], [1.0; 4]);
/// let mut scratch = vec![Complex::ZERO; irfftn_scratch_len(&[2, 2], &[0, 1])];
/// let zero = [Complex::ZERO];
/// irfftn_u(&bins, &zero, &[2, 2], &[0, 1], Norm::Backward, &mut out, &mut u, &mut scratch)?;
/// assert_eq!(u, [0.0; 4]);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// same as `irfftn`
/// in the gap list: same-as irfftn, which is not complete
pub fn irfftn_u<T: Float>(
    x: &[Complex<T>],
    std_dev: &[Complex<T>],
    shape: &[usize],
    axes: &[usize],
    norm: Norm,
    out: &mut [T],
    out_std_dev: &mut [T],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let lay = layout(shape, axes)?;
    exact("x", lay.half, x.len())?;
    exact("out", lay.total, out.len())?;
    check_std_dev("std_dev", std_dev, lay.half, |s| [s.re, s.im])?;
    exact("out_std_dev", lay.total, out_std_dev.len())?;
    check_scratch(irfftn_scratch_len(shape, axes), scratch.len())?;
    finite(x.iter().all(|v| v.re.is_finite() && v.im.is_finite()))?;
    let n = len_of(shape, &lay, lay.last, false);
    let step = step_of(shape, &lay, lay.last, true);
    let c = scale::<T>(shape, axes, Direction::Inverse, norm);
    for (j, to) in out_std_dev.iter_mut().enumerate() {
        let mut sum = T::ZERO;
        for k in 0..lay.half {
            let Some(p) = kernel::<T>(shape, axes, &lay, (k, j), (Direction::Inverse, 1)) else {
                continue;
            };
            let kl = k / step % (n / 2 + 1);
            let weight = if kl == 0 || 2 * kl == n {
                T::ONE
            } else {
                T::from_f64(2.0)
            };
            let s = std_dev.get(k).or_else(|| std_dev.first()).copied();
            let s = s.unwrap_or(Complex::ZERO);
            let (a, b) = (s.re * p.re, s.im * p.im);
            sum = sum + weight * weight * (a * a + b * b);
        }
        *to = c * sum.sqrt();
    }
    irfftn(x, shape, axes, norm, out, scratch)?;
    no_nan(
        "irfftn_u",
        out_std_dev.iter().copied().chain(out.iter().copied()),
    )
}

#[rustfmt::skip]
#[path = "generated/{source.name}"]
mod forms;
pub use forms::*;
