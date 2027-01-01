//! Fourier transforms of any length: complex, real and inverse real, with uncertainties.
//!
//! Lengths with factors 2, 3 and 5 use radix steps. Other lengths use Bluestein's method. The
//! caller gives the scratch buffer: its length is [`fft_scratch_len`] for every function here.

use crate::dft::{check_result, check_std_dev, factor, no_nan, parts_of, variances_of};
use crate::kernel::{Source, bluestein, bluestein_len, fill_roots, is_smooth, smooth};
use crate::{Complex, ComplexVariance, Direction, Error, Float, Norm};

/// Items of scratch that the transform of length `n` needs besides the `n` items of a result.
fn work_len(n: usize) -> usize {
    if is_smooth(n) {
        n
    } else {
        bluestein_len(n).map_or(usize::MAX, |m| m.saturating_mul(4))
    }
}

/// The length of the `scratch` slice that [`fft`], [`rfft`], [`irfft`] and their `_u` forms need
/// for `n` samples: `n` items, and the work of Bluestein's method when `n` has a prime factor
/// above 5. The value saturates at `usize::MAX` when it does not fit.
///
/// # How it fits
///
/// Call it before [`fft`](crate::fft), [`rfft`](crate::rfft), [`irfft`](crate::irfft) or a `_u` form, and make a `scratch` slice of that length. [`next_fast_len`](crate::next_fast_len) shows the lengths that need no extra work.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::fft_scratch_len;
/// assert_eq!(fft_scratch_len(8), 16);
/// assert!(fft_scratch_len(7) > 7);
/// ```
///
/// # References
///
/// method in `docs/methods/fourier.md#fft_scratch_len`
#[must_use]
pub fn fft_scratch_len(n: usize) -> usize {
    work_len(n).saturating_add(n)
}

/// The next length that is a product of 2, 3 and 5, and not below `n`.
///
/// # Errors
/// [`Error::InvalidInput`] naming `n` when `n` is 0; [`Error::Overflow`] when the result does not
/// fit in `usize`.
///
/// # How it fits
///
/// A length with only the factors 2, 3 and 5 uses the radix steps of [`fft`](crate::fft); other lengths use [Bluestein's method](https://en.wikipedia.org/wiki/Chirp_Z-transform) and need more scratch ([`fft_scratch_len`](crate::fft_scratch_len)). When you can pad your data with zeros, this gives the length to pad to. The padded transform has other bins than the unpadded one.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::next_fast_len;
/// assert_eq!(next_fast_len(13)?, 15);
/// assert_eq!(next_fast_len(1025)?, 1080);
/// assert!(next_fast_len(0).is_err());
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// method in `docs/methods/fourier.md#next_fast_len`
pub fn next_fast_len(n: usize) -> Result<usize, Error> {
    if n == 0 {
        return Err(Error::InvalidInput {
            name: "n",
            reason: "must be at least 1",
        });
    }
    let double = |mut v: usize| {
        while v < n {
            v = v.checked_mul(2)?;
        }
        Some(v)
    };
    let mut best: Option<usize> = None;
    let mut p5 = Some(1_usize);
    while let Some(a) = p5 {
        let mut p3 = Some(a);
        while let Some(b) = p3 {
            best = best.into_iter().chain(double(b)).min();
            p3 = if b >= n { None } else { b.checked_mul(3) };
        }
        p5 = if a >= n { None } else { a.checked_mul(5) };
    }
    best.ok_or(Error::Overflow {
        function: "next_fast_len",
    })
}

/// Checks a count of samples: from 1 to `2^32 - 1`.
fn check_n(name: &'static str, n: usize) -> Result<(), Error> {
    if n == 0 || u32::try_from(n).is_err() {
        return Err(Error::Length {
            name,
            expected: 1,
            found: n,
        });
    }
    Ok(())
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

/// Checks the scratch slice.
fn check_scratch(n: usize, found: usize) -> Result<(), Error> {
    let expected = fft_scratch_len(n);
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

/// Checks that all values are finite.
fn check_finite<T: Float>(values: impl Iterator<Item = T>) -> Result<(), Error> {
    let mut all = values;
    if all.all(Float::is_finite) {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        })
    }
}

/// The transform, not scaled, of the samples of `src` into `out`.
fn transform<T: Float>(
    src: &Source<'_, T>,
    n: usize,
    direction: Direction,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    if is_smooth(n) {
        let found = scratch.len();
        let table = scratch.get_mut(..n).ok_or(Error::Length {
            name: "scratch",
            expected: n,
            found,
        })?;
        fill_roots(table, direction);
        smooth(src, n, out, table);
        Ok(())
    } else {
        bluestein(src, n, direction, out, scratch)
    }
}

/// Multiplies each item by a real factor.
fn scale<T: Float>(values: &mut [Complex<T>], c: T) {
    let c = Complex::new(c, T::ZERO);
    for v in values {
        *v = *v * c;
    }
}

/// Finds which frequencies a list of complex samples contains, for a list of any length. This is the main Fourier transform of the library.
///
/// The complex Fourier transform of any length, with the conventions of numpy.
///
/// `out[k] = c * sum over j of x[j] e^(-+2 pi i j k / N)`; `c` comes from `norm`. The index
/// product is reduced modulo `N` before each angle. The result is the same bits on every platform.
///
/// # Errors
/// [`Error::Length`] when `x` is empty or has more than `2^32 - 1` items, when `out` does not have
/// the length of `x`, or when `scratch` is shorter than [`fft_scratch_len`]; [`Error::InvalidInput`]
/// naming `x` when a value is not finite, and also when the result is beyond the float range (an
/// overflow). After an overflow error `out` is not trusted: it may hold infinite or NaN values.
///
/// # How it fits
///
/// [`rfft`](crate::rfft) is the form for real samples. [`fft_u`](crate::fft_u) adds uncertainties, [`fftn`](crate::fftn) works on several axes and [`fft_batch`](crate::fft_batch) on rows of unequal length. [`fft_scratch_len`](crate::fft_scratch_len) gives the scratch size. Lengths with factors 2, 3 and 5 use [Cooley–Tukey](https://en.wikipedia.org/wiki/Cooley%E2%80%93Tukey_FFT_algorithm) steps; other lengths use [Bluestein's method](https://en.wikipedia.org/wiki/Chirp_Z-transform).
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{Complex, Direction, Norm, fft, fft_scratch_len};
/// let x = [Complex::new(1.0, 0.0), Complex::new(2.0, 0.0), Complex::new(4.0, 0.0)];
/// let mut out = [Complex::ZERO; 3];
/// let mut scratch = vec![Complex::ZERO; fft_scratch_len(3)];
/// fft(&x, Direction::Forward, Norm::Backward, &mut out, &mut scratch)?;
/// assert_eq!(out[0].re, 7.0);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// method in docs/methods/fourier.md#fft
/// cooley1965 (not read, algorithm)
/// bluestein1970 (not read, algorithm)
/// numpy-fft (not read, see-also)
/// in the gap list: only a paper that nobody read here (cooley1965, bluestein1970)
/// no derivation
pub fn fft<T: Float>(
    x: &[Complex<T>],
    direction: Direction,
    norm: Norm,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let n = x.len();
    check_n("x", n)?;
    check_exact("out", n, out.len())?;
    check_finite(x.iter().flat_map(|v| [v.re, v.im]))?;
    check_scratch(n, scratch.len())?;
    let get = |i: usize| x.get(i).copied().unwrap_or(Complex::ZERO);
    transform(&Source::new(&get), n, direction, out, scratch)?;
    scale(out, factor(n, direction, norm));
    check_result(out.iter().copied())
}

/// The variances of the bins `variance` of a transform of samples with independent errors.
///
/// `total` is the sum of the variances of both parts over all samples. `spectrum` is the
/// transform, in the same direction, of the differences of the two variances of each sample.
fn spread<T: Float>(total: T, spectrum: &[Complex<T>], c: T, variance: &mut [ComplexVariance<T>]) {
    let n = spectrum.len();
    let half = T::from_f64(0.5);
    let square = c * c;
    for (k, to) in variance.iter_mut().enumerate() {
        let twice = if k >= n - k { k - (n - k) } else { k + k };
        let p = spectrum.get(twice).copied().unwrap_or(Complex::ZERO);
        let part = |v: T| {
            if v > T::ZERO {
                v * square * half
            } else {
                T::ZERO
            }
        };
        *to = ComplexVariance {
            re: part(total + p.re),
            im: part(total - p.re),
            covariance: p.im * half * square,
        };
    }
}

/// The variances of both parts of sample `j` of a list with one item for all or one for each.
fn parts<T: Float>(std_dev: &[Complex<T>], j: usize) -> (T, T) {
    let s = std_dev
        .get(j)
        .or_else(|| std_dev.first())
        .copied()
        .unwrap_or(Complex::ZERO);
    (s.re * s.re, s.im * s.im)
}

/// Does the work of [`fft`](crate::fft) and also gives the variance of each result. Use it when the samples have measurement errors.
///
/// `std_dev` has one item for each sample, or one item for all: the standard uncertainty of the
/// real part and of the imaginary part. The errors of two samples, and of the two parts of a
/// sample, are independent. The transform is linear, so `variance` is exact. It comes from one
/// more transform: the squares of the kernel are a kernel at twice the frequency. `out` has the
/// same bits as the result of [`fft`].
///
/// # Errors
/// The errors of [`fft`], and an error that names `std_dev` or `variance` when a length is wrong
/// or a value is negative or not finite. The outputs are then unchanged.
///
/// # How it fits
///
/// [`polar`](crate::polar) turns a result and its variance into amplitude and phase. [`rfft_u`](crate::rfft_u) is the form for real samples. [`dft_direct_u`](crate::dft_direct_u) is the slow reference. The method is the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) of a linear map.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{Complex, ComplexVariance, Direction, Norm, fft_scratch_len, fft_u};
/// let x = [Complex::new(1.0, 0.0), Complex::new(2.0, 0.0)];
/// let std_dev = [Complex::new(3.0, 0.0), Complex::new(4.0, 0.0)];
/// let mut out = [Complex::ZERO; 2];
/// let mut variance = [ComplexVariance::ZERO; 2];
/// let mut scratch = vec![Complex::ZERO; fft_scratch_len(2)];
/// fft_u(&x, &std_dev, Direction::Forward, Norm::Backward, &mut out, &mut variance, &mut scratch)?;
/// assert_eq!(variance[0].re, 25.0);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// same as `fft`
/// in the gap list: same-as fft, which is not complete
pub fn fft_u<T: Float>(
    x: &[Complex<T>],
    std_dev: &[Complex<T>],
    direction: Direction,
    norm: Norm,
    out: &mut [Complex<T>],
    variance: &mut [ComplexVariance<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let n = x.len();
    check_n("x", n)?;
    check_std_dev("std_dev", std_dev, n, |s| [s.re, s.im])?;
    check_exact("variance", n, variance.len())?;
    check_exact("out", n, out.len())?;
    check_scratch(n, scratch.len())?;
    let diff = |j: usize| {
        let (p, q) = parts(std_dev, j);
        Complex::new(p - q, T::ZERO)
    };
    let total = (0..n).fold(T::ZERO, |sum, j| {
        let (p, q) = parts(std_dev, j);
        sum + (p + q)
    });
    check_finite(x.iter().flat_map(|v| [v.re, v.im]))?;
    transform(&Source::new(&diff), n, direction, out, scratch)?;
    spread(total, out, factor(n, direction, norm), variance);
    fft(x, direction, norm, out, scratch)?;
    no_nan("fft_u", variances_of(variance).chain(parts_of(out)))
}

/// Finds the frequencies in a list of real samples, such as sensor readings. It gives only the bins from frequency 0 up, because the other bins mirror them.
///
/// The Fourier transform of real samples: the `N / 2 + 1` bins from frequency 0 up, with the
/// conventions of numpy. The imaginary part of bin 0, and of bin `N / 2` for an even `N`, is 0.
///
/// `scratch` has the length [`fft_scratch_len`] of `x.len()`.
///
/// # Errors
/// [`Error::Length`] when `x` is empty or has more than `2^32 - 1` items, when `out` does not
/// have `x.len() / 2 + 1` items, or when `scratch` is too short; [`Error::InvalidInput`] naming
/// `x` when a value is not finite. `out` is then unchanged.
///
/// # How it fits
///
/// [`irfft`](crate::irfft) goes back to the samples. [`rfftfreq`](crate::rfftfreq) gives the frequency of each bin. [`fft`](crate::fft) takes complex samples and returns all `N` bins. [`rfft_u`](crate::rfft_u) adds uncertainties.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{Complex, Norm, fft_scratch_len, rfft};
/// let x = [1.0, 2.0, 3.0, 4.0];
/// let mut out = [Complex::ZERO; 3];
/// let mut scratch = vec![Complex::ZERO; fft_scratch_len(4)];
/// rfft(&x, Norm::Backward, &mut out, &mut scratch)?;
/// assert_eq!((out[0].re, out[2].re), (10.0, -2.0));
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// method in docs/methods/fourier.md#rfft
/// numpy-fft (not read, see-also)
/// in the gap list: only the numpy documentation, not read
pub fn rfft<T: Float>(
    x: &[T],
    norm: Norm,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let n = x.len();
    check_n("x", n)?;
    check_exact("out", n / 2 + 1, out.len())?;
    check_finite(x.iter().copied())?;
    check_scratch(n, scratch.len())?;
    let (buf, work) = scratch.split_at_mut_checked(n).ok_or(Error::Length {
        name: "scratch",
        expected: n,
        found: 0,
    })?;
    let get = |i: usize| Complex::new(x.get(i).copied().unwrap_or(T::ZERO), T::ZERO);
    transform(&Source::new(&get), n, Direction::Forward, buf, work)?;
    let c = Complex::new(factor(n, Direction::Forward, norm), T::ZERO);
    for (k, (to, v)) in out.iter_mut().zip(buf.iter()).enumerate() {
        let edge = k == 0 || 2 * k == n;
        *to = Complex::new((*v * c).re, if edge { T::ZERO } else { (*v * c).im });
    }
    check_result(out.iter().copied())
}

/// Does the work of [`rfft`](crate::rfft) and also gives the variance of each bin. Use it when the real samples have measurement errors.
///
/// `std_dev` has one item for each sample, or one item for all. The errors of two samples are
/// independent. `variance` has one item for each bin and is exact. `out` has the same bits as the
/// result of [`rfft`].
///
/// # Errors
/// The errors of [`rfft`], and an error that names `std_dev` or `variance` when a length is wrong
/// or a value is negative or not finite. The outputs are then unchanged.
///
/// # How it fits
///
/// [`fft_u`](crate::fft_u) is the form for complex samples. [`polar`](crate::polar) turns a bin and its variance into amplitude and phase. [`irfft_u`](crate::irfft_u) carries the uncertainty back to the samples.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{Complex, ComplexVariance, Norm, fft_scratch_len, rfft_u};
/// let x = [1.0, 2.0];
/// let mut out = [Complex::ZERO; 2];
/// let mut variance = [ComplexVariance::ZERO; 2];
/// let mut scratch = vec![Complex::ZERO; fft_scratch_len(2)];
/// rfft_u(&x, &[0.5], Norm::Backward, &mut out, &mut variance, &mut scratch)?;
/// assert_eq!(variance[0].re, 0.5);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// same as `rfft`
/// in the gap list: same-as rfft, which is not complete
pub fn rfft_u<T: Float>(
    x: &[T],
    std_dev: &[T],
    norm: Norm,
    out: &mut [Complex<T>],
    variance: &mut [ComplexVariance<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let n = x.len();
    check_n("x", n)?;
    check_std_dev("std_dev", std_dev, n, |s| [s, s])?;
    check_exact("variance", n / 2 + 1, variance.len())?;
    check_exact("out", n / 2 + 1, out.len())?;
    check_scratch(n, scratch.len())?;
    check_finite(x.iter().copied())?;
    let var = |j: usize| {
        let s = std_dev.get(j).or_else(|| std_dev.first()).copied();
        s.map_or(T::ZERO, |s| s * s)
    };
    let get = |j: usize| Complex::new(var(j), T::ZERO);
    let total = (0..n).fold(T::ZERO, |sum, j| sum + var(j));
    let (buf, work) = scratch.split_at_mut_checked(n).ok_or(Error::Length {
        name: "scratch",
        expected: n,
        found: 0,
    })?;
    transform(&Source::new(&get), n, Direction::Forward, buf, work)?;
    spread(total, buf, factor(n, Direction::Forward, norm), variance);
    rfft(x, norm, out, scratch)?;
    no_nan("rfft_u", variances_of(variance).chain(parts_of(out)))
}

/// Bin `i` of the whole spectrum from its half, by the symmetry of a real signal. The imaginary
/// part of bin 0, and of bin `N / 2` for an even `N`, is not used.
fn whole<T: Float>(x: &[Complex<T>], n: usize, i: usize) -> Complex<T> {
    let (k, flip) = if 2 * i > n { (n - i, true) } else { (i, false) };
    let v = x.get(k).copied().unwrap_or(Complex::ZERO);
    if k == 0 || 2 * k == n {
        Complex::new(v.re, T::ZERO)
    } else if flip {
        Complex::new(v.re, -v.im)
    } else {
        v
    }
}

/// Goes back from the bins of [`rfft`](crate::rfft) to the real samples. Give it `N / 2 + 1` bins and an `out` slice of `N` items.
///
/// The inverse of [`rfft`]: the `N` real samples from the `N / 2 + 1` bins, where `N` is
/// `out.len()`.
///
/// For an even `N` the last bin counts one time and its imaginary part is not used; nor is the
/// imaginary part of bin 0. `scratch` has the length [`fft_scratch_len`] of `out.len()`.
///
/// # Errors
/// [`Error::Length`] when `out` is empty or has more than `2^32 - 1` items, when `x` does not
/// have `out.len() / 2 + 1` items, or when `scratch` is too short; [`Error::InvalidInput`] naming
/// `x` when a value is not finite. `out` is then unchanged.
///
/// # How it fits
///
/// It undoes [`rfft`](crate::rfft) when `norm` is the same in both calls. [`rfftfreq`](crate::rfftfreq) gives the frequency of each input bin. [`irfft_u`](crate::irfft_u) adds uncertainties.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{Complex, Norm, fft_scratch_len, irfft};
/// let x = [Complex::new(10.0, 0.0), Complex::new(-2.0, 2.0), Complex::new(-2.0, 0.0)];
/// let mut out = [0.0; 4];
/// let mut scratch = vec![Complex::ZERO; fft_scratch_len(4)];
/// irfft(&x, Norm::Backward, &mut out, &mut scratch)?;
/// assert_eq!(out, [1.0, 2.0, 3.0, 4.0]);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// method in docs/methods/fourier.md#irfft
/// numpy-fft (not read, see-also)
/// in the gap list: only the numpy documentation, not read
pub fn irfft<T: Float>(
    x: &[Complex<T>],
    norm: Norm,
    out: &mut [T],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let n = out.len();
    check_n("out", n)?;
    check_exact("x", n / 2 + 1, x.len())?;
    check_finite(x.iter().flat_map(|v| [v.re, v.im]))?;
    check_scratch(n, scratch.len())?;
    let (buf, work) = scratch.split_at_mut_checked(n).ok_or(Error::Length {
        name: "scratch",
        expected: n,
        found: 0,
    })?;
    let get = |i: usize| whole(x, n, i);
    transform(&Source::new(&get), n, Direction::Inverse, buf, work)?;
    let c = factor::<T>(n, Direction::Inverse, norm);
    for (to, v) in out.iter_mut().zip(buf.iter()) {
        *to = v.re * c;
    }
    check_result(out.iter().map(|&v| Complex::new(v, T::ZERO)))
}

/// Does the work of [`irfft`](crate::irfft) and also gives the standard uncertainty of each sample. Use it when the bins have errors.
///
/// `std_dev` has one item for each bin, or one item for all: the standard uncertainty of the real
/// part and of the imaginary part. The errors of the bins are independent, as the caller gives
/// them; the mirror bins of the whole spectrum are not independent copies. `out_std_dev` is the
/// standard uncertainty of each sample, exact. `out` has the same bits as the result of [`irfft`].
///
/// # Errors
/// The errors of [`irfft`], and an error that names `std_dev` or `out_std_dev` when a length is
/// wrong or a value is negative or not finite. The outputs are then unchanged.
///
/// # How it fits
///
/// [`rfft_u`](crate::rfft_u) is the matching forward function. [`irfft`](crate::irfft) gives the same samples without uncertainties. The method is the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) of a linear map.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{Complex, Norm, fft_scratch_len, irfft_u};
/// let x = [Complex::new(2.0, 0.0), Complex::new(1.0, 0.0)];
/// let std_dev = [Complex::new(0.5, 0.0)];
/// let (mut out, mut u) = ([0.0; 2], [0.0; 2]);
/// let mut scratch = vec![Complex::ZERO; fft_scratch_len(2)];
/// irfft_u(&x, &std_dev, Norm::Forward, &mut out, &mut u, &mut scratch)?;
/// assert_eq!(out[0], 3.0);
/// assert!((u[0] - 0.5_f64.sqrt()).abs() < 1e-12);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// same as `irfft`
/// in the gap list: same-as irfft, which is not complete
pub fn irfft_u<T: Float>(
    x: &[Complex<T>],
    std_dev: &[Complex<T>],
    norm: Norm,
    out: &mut [T],
    out_std_dev: &mut [T],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let n = out.len();
    check_n("out", n)?;
    check_std_dev("std_dev", std_dev, n / 2 + 1, |s| [s.re, s.im])?;
    check_exact("out_std_dev", n, out_std_dev.len())?;
    check_exact("x", n / 2 + 1, x.len())?;
    check_scratch(n, scratch.len())?;
    let twice = T::from_f64(2.0);
    let bin = |k: usize| parts(std_dev, k);
    let inner = |k: usize| k > 0 && 2 * k < n;
    let mut base = (0..=n / 2).filter(|&k| inner(k)).fold(T::ZERO, |sum, k| {
        let (p, q) = bin(k);
        sum + twice * (p + q)
    });
    base = base + bin(0).0 + if n % 2 == 0 { bin(n / 2).0 } else { T::ZERO };
    let diff = |k: usize| {
        let (p, q) = bin(k);
        Complex::new(if inner(k) { twice * (p - q) } else { T::ZERO }, T::ZERO)
    };
    irfft(x, norm, out, scratch)?;
    let (buf, work) = scratch.split_at_mut_checked(n).ok_or(Error::Length {
        name: "scratch",
        expected: n,
        found: 0,
    })?;
    transform(&Source::new(&diff), n, Direction::Inverse, buf, work)?;
    let c = factor::<T>(n, Direction::Inverse, norm);
    for (j, to) in out_std_dev.iter_mut().enumerate() {
        let k = if j >= n - j { j - (n - j) } else { j + j };
        let d = buf.get(k).map_or(T::ZERO, |v| v.re);
        let v = (base + d) * c * c;
        *to = if v > T::ZERO { v.sqrt() } else { T::ZERO };
    }
    no_nan(
        "irfft_u",
        out_std_dev.iter().copied().chain(out.iter().copied()),
    )
}

#[rustfmt::skip]
#[path = "generated/fourier.rs"]
mod forms;
pub use forms::*;
