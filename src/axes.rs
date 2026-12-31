//! Transforms along chosen axes of an N-d array, frequency lists and shifts.
//!
//! The array is a slice in C order: the last index is the fastest. A `shape` lists the length of
//! each axis. The work goes one line at a time through the `scratch` slice of the caller.

use crate::dft::{check_std_dev, factor, no_nan, parts_of, real, variances_of};
use crate::{Complex, ComplexVariance, Direction, Error, Float, Norm, fft, fft_scratch_len};

/// Checks `shape` and `axes`, and gives the number of items of the array.
fn check_layout(shape: &[usize], axes: &[usize]) -> Result<usize, Error> {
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
    Ok(total)
}

/// Checks that a slice has exactly the length `expected`.
fn check_exact(name: &'static str, expected: usize, found: usize) -> Result<(), Error> {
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

/// The distance in items between two neighbours along `axis`.
fn stride(shape: &[usize], axis: usize) -> usize {
    shape.iter().skip(axis + 1).product()
}

/// The length of the `scratch` slice that [`fftn`] and [`fftn_u`] need: two lines and the scratch
/// of one line, for the longest of the `axes`. An axis that is not in `shape` counts as 0. The
/// value saturates at `usize::MAX` when it does not fit.
///
/// # How it fits
///
/// Call it before [`fftn`](crate::fftn) or [`fftn_u`](crate::fftn_u), and make a `scratch` slice of that length. It is built from [`fft_scratch_len`](crate::fft_scratch_len).
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{fft_scratch_len, fftn_scratch_len};
/// assert_eq!(fftn_scratch_len(&[3, 4], &[0, 1]), 8 + fft_scratch_len(4));
/// ```
///
/// # References
///
/// method in `docs/methods/axes.md#fftn_scratch_len`
#[must_use]
pub fn fftn_scratch_len(shape: &[usize], axes: &[usize]) -> usize {
    axes.iter()
        .filter_map(|&a| shape.get(a).copied())
        .map(|n| n.saturating_mul(2).saturating_add(fft_scratch_len(n)))
        .max()
        .unwrap_or(0)
}

/// Transforms each line along each of `axes` in `data`. The shape and the scratch are checked.
fn along<T: Float>(
    data: &mut [Complex<T>],
    shape: &[usize],
    axes: &[usize],
    direction: Direction,
    norm: Norm,
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let short = |found: usize| Error::Length {
        name: "scratch",
        expected: fftn_scratch_len(shape, axes),
        found,
    };
    let found = scratch.len();
    for &axis in axes {
        let n = shape.get(axis).copied().unwrap_or(1);
        let step = stride(shape, axis);
        let (line, rest) = scratch
            .split_at_mut_checked(n)
            .ok_or_else(|| short(found))?;
        let (result, work) = rest.split_at_mut_checked(n).ok_or_else(|| short(found))?;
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
    }
    Ok(())
}

/// Applies the Fourier transform along the axes that you choose of a multi-dimensional array, such as an image or a data cube.
///
/// The Fourier transform along each of `axes` of an N-d array, with the conventions of numpy.
///
/// `shape` gives the length of each axis, and `x` holds the items in C order. The result has the
/// same shape. Each axis is scaled by `norm` with its own length, so the whole factor is the one
/// of numpy `fftn` with the same `norm`. The axes can come in any order. No axis can occur two
/// times. With no axes the result is a copy of `x`.
///
/// `scratch` has at least [`fftn_scratch_len`] items.
///
/// # Errors
/// [`Error::InvalidInput`] naming `shape` when a length is 0 or above `2^32 - 1`, naming `axes`
/// when an axis occurs two times or is not in the shape, and naming `x` when a value is not
/// finite; [`Error::Overflow`] when the shape has too many items; [`Error::Length`] when `x` or
/// `out` does not have the items of the shape, or when `scratch` is too short. Each error from
/// the rules above leaves `out` unchanged. A value that grows beyond the float range during the
/// work gives an error that names `x`; `out` then holds part of the work.
///
/// # How it fits
///
/// With one axis it does the work of [`fft`](crate::fft) on each line. [`transform_axes`](crate::transform_axes) lets each axis have a different transform. [`fftshift`](crate::fftshift) moves the zero frequency to the middle for a plot. [`fftn_u`](crate::fftn_u) adds uncertainties and [`fftn_scratch_len`](crate::fftn_scratch_len) gives the scratch size.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{Complex, Direction, Norm, fftn, fftn_scratch_len};
/// let x = [1.0, 2.0, 3.0, 4.0].map(|v| Complex::new(v, 0.0));
/// let mut out = [Complex::ZERO; 4];
/// let mut scratch = vec![Complex::ZERO; fftn_scratch_len(&[2, 2], &[0, 1])];
/// fftn(&x, &[2, 2], &[0, 1], Direction::Forward, Norm::Backward, &mut out, &mut scratch)?;
/// assert_eq!(out[0].re, 10.0);
/// assert_eq!(out[3].re, 0.0);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// method in docs/methods/axes.md#fftn
/// numpy-fft (not read, see-also)
/// in the gap list: only the numpy documentation, not read
pub fn fftn<T: Float>(
    x: &[Complex<T>],
    shape: &[usize],
    axes: &[usize],
    direction: Direction,
    norm: Norm,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let total = check_layout(shape, axes)?;
    check_exact("x", total, x.len())?;
    check_exact("out", total, out.len())?;
    let expected = fftn_scratch_len(shape, axes);
    check_exact_min("scratch", expected, scratch.len())?;
    if !x.iter().all(|v| v.re.is_finite() && v.im.is_finite()) {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        });
    }
    out.copy_from_slice(x);
    along(out, shape, axes, direction, norm, scratch)
}

/// Checks that a slice has at least `expected` items.
fn check_exact_min(name: &'static str, expected: usize, found: usize) -> Result<(), Error> {
    if found >= expected {
        Ok(())
    } else {
        Err(Error::Length {
            name,
            expected,
            found,
        })
    }
}

/// Does the work of [`fftn`](crate::fftn) and also gives the variance of each result. Use it when the array has measurement errors.
///
/// `std_dev` has one item for each sample, or one item for all: the standard uncertainty of the
/// real part and of the imaginary part. The errors of two samples, and of the two parts of a
/// sample, are independent. The transform is linear, so `variance` is exact. It cannot come from
/// the rule of one axis applied axis by axis, because the errors of the outputs of the first axis
/// are not independent. It comes from one more transform of the differences of the two variances
/// of each sample over all axes, read at twice each frequency. `out` has the same bits as the
/// result of [`fftn`].
///
/// # Errors
/// The errors of [`fftn`], and an error that names `std_dev` or `variance` when a length is wrong
/// or a value is negative or not finite. The outputs are then unchanged.
///
/// # How it fits
///
/// [`fftn`](crate::fftn) gives the same values without variances. [`fft_u`](crate::fft_u) is the case of one axis. [`transform_axes_u`](crate::transform_axes_u) allows a different transform on each axis. The method is the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) of a linear map.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{
///     Complex, ComplexVariance, Direction, Norm, fftn_scratch_len, fftn_u,
/// };
/// let x = [1.0, 2.0, 3.0, 4.0].map(|v| Complex::new(v, 0.0));
/// let std_dev = [Complex::new(1.0, 0.0)];
/// let (mut out, mut variance) = ([Complex::ZERO; 4], [ComplexVariance::ZERO; 4]);
/// let mut scratch = vec![Complex::ZERO; fftn_scratch_len(&[2, 2], &[0, 1])];
/// fftn_u(
///     &x, &std_dev, &[2, 2], &[0, 1], (Direction::Forward, Norm::Backward),
///     &mut out, &mut variance, &mut scratch,
/// )?;
/// assert_eq!(variance[0].re, 4.0);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// same as `fftn`
/// in the gap list: same-as fftn, which is not complete
pub fn fftn_u<T: Float>(
    x: &[Complex<T>],
    std_dev: &[Complex<T>],
    shape: &[usize],
    axes: &[usize],
    (direction, norm): (Direction, Norm),
    out: &mut [Complex<T>],
    variance: &mut [ComplexVariance<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let total = check_layout(shape, axes)?;
    check_exact("x", total, x.len())?;
    check_exact("out", total, out.len())?;
    check_std_dev("std_dev", std_dev, total, |s| [s.re, s.im])?;
    check_exact("variance", total, variance.len())?;
    check_exact_min("scratch", fftn_scratch_len(shape, axes), scratch.len())?;
    if !x.iter().all(|v| v.re.is_finite() && v.im.is_finite()) {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        });
    }
    let parts = |j: usize| {
        let s = std_dev
            .get(j)
            .or_else(|| std_dev.first())
            .copied()
            .unwrap_or(Complex::ZERO);
        (s.re * s.re, s.im * s.im)
    };
    for (j, (to, v)) in out.iter_mut().zip(variance.iter_mut()).enumerate() {
        let (p, q) = parts(j);
        *to = Complex::new(p - q, T::ZERO);
        *v = ComplexVariance {
            re: p + q,
            ..ComplexVariance::ZERO
        };
    }
    // Each item of `variance.re` becomes the sum over the lines through it, for all the axes.
    for &axis in axes {
        let n = shape.get(axis).copied().unwrap_or(1);
        let step = stride(shape, axis);
        for start in (0..total).filter(|s| (s / step) % n == 0) {
            let at = |i: usize| start + i * step;
            let line = (0..n).fold(T::ZERO, |sum, i| {
                sum + variance.get(at(i)).map_or(T::ZERO, |v| v.re)
            });
            for i in 0..n {
                if let Some(v) = variance.get_mut(at(i)) {
                    v.re = line;
                }
            }
        }
    }
    // The factor is 1 for this pair, so the spectrum is not scaled.
    let plain = match direction {
        Direction::Forward => Norm::Backward,
        Direction::Inverse => Norm::Forward,
    };
    along(out, shape, axes, direction, plain, scratch)?;
    let c = axes.iter().fold(T::ONE, |c, &a| {
        c * factor::<T>(shape.get(a).copied().unwrap_or(1), direction, norm)
    });
    let (half, square) = (T::from_f64(0.5), c * c);
    let part = |v: T| {
        if v > T::ZERO {
            v * square * half
        } else {
            T::ZERO
        }
    };
    for (k, to) in variance.iter_mut().enumerate() {
        let mut twice = k;
        for &a in axes {
            let n = shape.get(a).copied().unwrap_or(1);
            let step = stride(shape, a);
            let ka = (k / step) % n;
            let da = if ka >= n - ka { ka - (n - ka) } else { ka + ka };
            twice = twice - ka * step + da * step;
        }
        let p = out.get(twice).copied().unwrap_or(Complex::ZERO);
        let sum = to.re;
        *to = ComplexVariance {
            re: part(sum + p.re),
            im: part(sum - p.re),
            covariance: p.im * half * square,
        };
    }
    fftn(x, shape, axes, direction, norm, out, scratch)?;
    no_nan("fftn_u", variances_of(variance).chain(parts_of(out)))
}

/// Lists the frequency that belongs to each bin of [`fft`](crate::fft), so that you can label a spectrum.
///
/// The sample frequencies of a transform of `out.len()` samples, in cycles for each unit of the
/// sample spacing, in the order of numpy `fftfreq`: `0, 1, ..., (n - 1) / 2, -(n / 2), ..., -1`
/// each divided by `n * spacing`.
///
/// # Errors
/// [`Error::Length`] naming `out` when it is empty or has more than `2^32 - 1` items;
/// [`Error::InvalidInput`] naming `spacing` when it is 0 or not finite. `out` is then unchanged.
///
/// # How it fits
///
/// Use it with [`fft`](crate::fft) or [`fftn`](crate::fftn). [`rfftfreq`](crate::rfftfreq) is the list for [`rfft`](crate::rfft). [`fftshift`](crate::fftshift) sorts the list, and the spectrum, from the lowest to the highest frequency.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::fftfreq;
/// let mut out = [0.0; 5];
/// fftfreq(1.0, &mut out)?;
/// assert_eq!(out, [0.0, 0.2, 0.4, -0.4, -0.2]);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// method in docs/methods/axes.md#fftfreq
/// numpy-fft (not read, see-also)
pub fn fftfreq<T: Float>(spacing: T, out: &mut [T]) -> Result<(), Error> {
    let n = out.len();
    check_freq(n, spacing, "out")?;
    let scale = real::<T>(n) * spacing;
    let last = (n - 1) / 2;
    for (k, to) in out.iter_mut().enumerate() {
        let i = if k <= last {
            real::<T>(k)
        } else {
            T::ZERO - real::<T>(n - k)
        };
        *to = i / scale;
    }
    Ok(())
}

/// Checks the count and the spacing of a list of frequencies.
fn check_freq<T: Float>(n: usize, spacing: T, name: &'static str) -> Result<(), Error> {
    if n == 0 || u32::try_from(n).is_err() {
        return Err(Error::Length {
            name,
            expected: 1,
            found: n,
        });
    }
    if !spacing.is_finite() || spacing == T::ZERO {
        return Err(Error::InvalidInput {
            name: "spacing",
            reason: "must be finite and not zero",
        });
    }
    Ok(())
}

/// Lists the frequency that belongs to each bin of [`rfft`](crate::rfft), so that you can label a spectrum.
///
/// The frequencies of the bins of [`crate::rfft`] for `n` samples: `0, 1, ..., n / 2` each divided
/// by `n * spacing`, as numpy `rfftfreq`. The length of `out` alone does not give `n`, so `n` is an
/// argument.
///
/// # Errors
/// [`Error::Length`] naming `n` when it is 0 or above `2^32 - 1`, and naming `out` when it does
/// not have `n / 2 + 1` items; [`Error::InvalidInput`] naming `spacing` when it is 0 or not
/// finite. `out` is then unchanged.
///
/// # How it fits
///
/// Use it with [`rfft`](crate::rfft) and [`irfft`](crate::irfft). [`fftfreq`](crate::fftfreq) is the list for [`fft`](crate::fft), which also has negative frequencies.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::rfftfreq;
/// let mut out = [0.0; 3];
/// rfftfreq(4, 0.5, &mut out)?;
/// assert_eq!(out, [0.0, 0.5, 1.0]);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// method in docs/methods/axes.md#rfftfreq
/// numpy-fft (not read, see-also)
pub fn rfftfreq<T: Float>(n: usize, spacing: T, out: &mut [T]) -> Result<(), Error> {
    check_freq(n, spacing, "n")?;
    check_exact("out", n / 2 + 1, out.len())?;
    let scale = real::<T>(n) * spacing;
    for (k, to) in out.iter_mut().enumerate() {
        *to = real::<T>(k) / scale;
    }
    Ok(())
}

/// Reverses the items `from..to` of the line that starts at `start` with distance `step`.
fn reverse<T>(x: &mut [T], start: usize, step: usize, from: usize, to: usize) {
    let (mut a, mut b) = (from, to);
    while a + 1 < b {
        b -= 1;
        x.swap(start + a * step, start + b * step);
        a += 1;
    }
}

/// Rolls each line along each axis to the right; `inverse` gives the other direction of the shift.
fn roll<T>(x: &mut [T], shape: &[usize], axes: &[usize], inverse: bool) -> Result<(), Error> {
    let total = check_layout(shape, axes)?;
    check_exact("x", total, x.len())?;
    for &axis in axes {
        let n = shape.get(axis).copied().unwrap_or(1);
        let step = stride(shape, axis);
        let r = if inverse { n - n / 2 } else { n / 2 };
        for start in 0..total {
            if (start / step) % n == 0 {
                reverse(x, start, step, 0, n);
                reverse(x, start, step, 0, r);
                reverse(x, start, step, r, n);
            }
        }
    }
    Ok(())
}

/// Moves the zero frequency to the middle of each of the chosen axes, in place. Use it to draw a spectrum with the lowest frequency in the centre.
///
/// Moves the zero frequency to the middle of each of `axes`, in place, as numpy `fftshift`.
///
/// # Errors
/// The shape and axes errors of [`fftn`]; [`Error::Length`] naming `x` when it does not have the
/// items of the shape. `x` is then unchanged.
///
/// # How it fits
///
/// Apply it to the output of [`fft`](crate::fft) or [`fftn`](crate::fftn), and to the list of [`fftfreq`](crate::fftfreq), to keep the two in the same order. [`ifftshift`](crate::ifftshift) undoes it.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::fftshift;
/// let mut x = [0, 1, 2, 3, -4, -3, -2, -1];
/// fftshift(&mut x, &[8], &[0])?;
/// assert_eq!(x, [-4, -3, -2, -1, 0, 1, 2, 3]);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// method in docs/methods/axes.md#fftshift
/// numpy-fft (not read, see-also)
pub fn fftshift<T>(x: &mut [T], shape: &[usize], axes: &[usize]) -> Result<(), Error> {
    roll(x, shape, axes, false)
}

/// Undoes [`fftshift`](crate::fftshift): it moves the zero frequency back to the first item of each of the chosen axes, in place.
///
/// The inverse of [`fftshift`], in place, as numpy `ifftshift`.
///
/// # Errors
/// The errors of [`fftshift`].
///
/// # How it fits
///
/// Use it before [`fft`](crate::fft) or [`fftn`](crate::fftn) when a spectrum is in the centred order, for example one that you shifted with [`fftshift`](crate::fftshift).
///
/// # Examples
/// ```
/// use ricemath_spectral_core::ifftshift;
/// let mut x = [-2, -1, 0, 1, 2];
/// ifftshift(&mut x, &[5], &[0])?;
/// assert_eq!(x, [0, 1, 2, -2, -1]);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// method in docs/methods/axes.md#ifftshift
/// numpy-fft (not read, see-also)
pub fn ifftshift<T>(x: &mut [T], shape: &[usize], axes: &[usize]) -> Result<(), Error> {
    roll(x, shape, axes, true)
}

#[rustfmt::skip]
#[path = "generated/{source.name}"]
mod forms;
pub use forms::*;
