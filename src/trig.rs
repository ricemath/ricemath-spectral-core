//! Cosine and sine transforms of types V to VIII, the Hartley transform, the MDCT and the Walsh-Hadamard transform, each from its defining sum.

use crate::dft::{check_std_dev, no_nan, real};
use crate::{Error, Float, Norm, RealKind};

/// Order of the Walsh-Hadamard outputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WalshOrder {
    /// Natural (Hadamard) order.
    Natural,
    /// Sequency order: by the number of sign changes of each row.
    Sequency,
}

/// Doubled offsets `(a, b)` of the kernel, the sine flag, and the kind of the inverse with its edge weights `(in first, in last, out first, out last)` halved when true.
struct Spec {
    a: usize,
    b: usize,
    sa: usize,
    sb: usize,
    sine: bool,
    long: bool,
    inverse: RealKind,
    half: [bool; 4],
}

fn spec(kind: RealKind) -> Spec {
    use RealKind::{Dct5, Dct6, Dct7, Dct8, Dst5, Dst6, Dst7, Dst8};
    let s = |a, b, sa, sb, sine, long, inverse, half| Spec {
        a,
        b,
        sa,
        sb,
        sine,
        long,
        inverse,
        half,
    };
    match kind {
        Dct5 => s(0, 0, 0, 0, false, false, Dct5, [true, false, true, false]),
        Dct6 => s(1, 0, 0, 0, false, false, Dct7, [true, false, false, true]),
        Dct7 => s(0, 1, 0, 0, false, false, Dct6, [false, true, true, false]),
        Dct8 => s(1, 1, 0, 0, false, true, Dct8, [false; 4]),
        Dst5 => s(0, 0, 1, 1, true, true, Dst5, [false; 4]),
        Dst6 => s(1, 0, 0, 1, true, true, Dst7, [false; 4]),
        Dst7 => s(0, 1, 1, 0, true, true, Dst6, [false; 4]),
        Dst8 => s(1, 1, 0, 0, true, false, Dst8, [false, true, false, true]),
        // Only types V to VIII reach this module; `real_transform` routes the rest elsewhere.
        other => s(0, 0, 0, 0, false, false, other, [false; 4]),
    }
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

fn finite<T: Float>(name: &'static str, x: &[T]) -> Result<(), Error> {
    if x.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name,
            reason: "must be finite",
        })
    }
}

/// `pi * r / (2m)` for the doubled-index product `r`, reduced to one turn.
fn angle<T: Float>(u: usize, v: usize, m: usize) -> Result<T, Error> {
    let r = u
        .checked_mul(v)
        .ok_or(Error::Overflow { function: "trig" })?
        % (4 * m);
    Ok(T::from_f64(core::f64::consts::PI) * real::<T>(r) / real::<T>(2 * m))
}

/// Scale of the forward and the inverse direction. Their product is `4/M`.
fn scales<T: Float>(m: usize, norm: Norm, inverse: bool) -> T {
    let f = T::from_f64(4.0) / real::<T>(m);
    match (norm, inverse) {
        (Norm::Backward, false) | (Norm::Forward, true) => T::ONE,
        (Norm::Backward, true) | (Norm::Forward, false) => f,
        (Norm::Ortho, _) => f.sqrt(),
    }
}

fn check_trig<T: Float>(x: &[T], out: &[T]) -> Result<(), Error> {
    if x.is_empty() {
        return Err(Error::Length {
            name: "x",
            expected: 1,
            found: 0,
        });
    }
    exact("out", x.len(), out.len())?;
    finite("x", x)
}

fn trig_core<T: Float>(
    x: &[T],
    sd: Option<&[T]>,
    kind: RealKind,
    norm: Norm,
    inverse: bool,
    half: [bool; 4],
    out: &mut [T],
) -> Result<(), Error> {
    let n = x.len();
    let sp = spec(kind);
    let m = if sp.long { 2 * n + 1 } else { 2 * n - 1 };
    let w = |i: usize, first: bool, last: bool| -> T {
        let h = u8::from(i == 0 && first) + u8::from(i + 1 == n && last);
        T::from_f64(match h {
            0 => 1.0,
            1 => 0.5,
            _ => 0.25,
        })
    };
    let (iw, ow) = if inverse {
        ([half[0], half[1]], [half[2], half[3]])
    } else {
        ([false; 2], [false; 2])
    };
    let sc = scales::<T>(m, norm, inverse);
    for (k, to) in out.iter_mut().enumerate() {
        let (mut sum, mut var) = (T::ZERO, T::ZERO);
        for (j, v) in x.iter().enumerate() {
            let t = angle::<T>(2 * j + sp.a + 2 * sp.sa, 2 * k + sp.b + 2 * sp.sb, m)?;
            let (s, c) = t.sin_cos();
            let c = if sp.sine { s } else { c } * w(j, iw[0], iw[1]);
            sum = sum + *v * c;
            if let Some(sd) = sd {
                let d = sd.get(j).or(sd.first()).copied().unwrap_or(T::ZERO) * c;
                var = var + d * d;
            }
        }
        let o = w(k, ow[0], ow[1]);
        *to = if sd.is_some() {
            var.sqrt() * o * sc
        } else {
            sum * o * sc
        };
    }
    Ok(())
}

fn trig_run<T: Float>(
    x: &[T],
    kind: RealKind,
    norm: Norm,
    inverse: bool,
    out: &mut [T],
) -> Result<(), Error> {
    check_trig(x, out)?;
    let half = spec(kind).half;
    let kind = if inverse { spec(kind).inverse } else { kind };
    trig_core(x, None, kind, norm, inverse, half, out)
}

/// Cosine or sine transform of type V to VIII by the defining sum (cost `n^2`, no scratch).
///
/// Backward norm: no scale. Forward norm: scale `4/M`. Ortho norm: scale `2/sqrt(M)` in both directions. The cost is `n^2`.
///
/// # Errors
/// `x` empty or not finite; `out` of a different length from `x`.
pub(crate) fn trig_transform<T: Float>(
    x: &[T],
    kind: RealKind,
    norm: Norm,
    out: &mut [T],
) -> Result<(), Error> {
    trig_run(x, kind, norm, false, out)
}

/// Inverse of `trig_transform`: types V and VIII are their own inverse and types VI and VII swap, each with edge weights of one half. Use the same `kind` and `norm`.
///
/// # Errors
/// The same as `trig_transform`.
pub(crate) fn inverse_trig_transform<T: Float>(
    x: &[T],
    kind: RealKind,
    norm: Norm,
    out: &mut [T],
) -> Result<(), Error> {
    trig_run(x, kind, norm, true, out)
}

/// `trig_transform` with the exact standard uncertainty of each result for independent sample errors. `std_dev` has one value or one per sample.
///
/// # Errors
/// The errors of `trig_transform`; `std_dev` of a wrong length or not finite and not negative; `std_out` of a different length from `x`.
pub(crate) fn trig_transform_u<T: Float>(
    x: &[T],
    std_dev: &[T],
    kind: RealKind,
    norm: Norm,
    out: &mut [T],
    std_out: &mut [T],
) -> Result<(), Error> {
    check_std_dev("std_dev", std_dev, x.len(), |s| [s, s])?;
    exact("std_out", x.len(), std_out.len())?;
    trig_run(x, kind, norm, false, out)?;
    trig_core(x, Some(std_dev), kind, norm, false, [false; 4], std_out)
}

fn hartley_core<T: Float>(x: &[T], sd: Option<&[T]>, norm: Norm, inverse: bool, out: &mut [T]) {
    let n = x.len();
    let sc = match (norm, inverse) {
        (Norm::Ortho, _) => T::ONE / real::<T>(n).sqrt(),
        (Norm::Backward, true) | (Norm::Forward, false) => T::ONE / real::<T>(n),
        _ => T::ONE,
    };
    for (k, to) in out.iter_mut().enumerate() {
        let (mut sum, mut var) = (T::ZERO, T::ZERO);
        for (j, v) in x.iter().enumerate() {
            let t =
                T::from_f64(core::f64::consts::PI) * real::<T>(2 * ((j * k) % n)) / real::<T>(n);
            let (s, c) = t.sin_cos();
            sum = sum + *v * (c + s);
            if let Some(sd) = sd {
                let d = sd.get(j).or(sd.first()).copied().unwrap_or(T::ZERO) * (c + s);
                var = var + d * d;
            }
        }
        *to = if sd.is_some() { var.sqrt() } else { sum } * sc;
    }
}

/// Discrete Hartley transform, `y[k] = sum_j x[j] * (cos(2*pi*j*k/n) + sin(2*pi*j*k/n))`, by the defining sum.
///
/// Backward norm: no scale. Forward norm: scale `1/n`. Ortho norm: scale `1/sqrt(n)`. The transform is its own inverse up to the scale. The cost is `n^2`.
///
/// # Units
/// `x` has any unit `u`; `out` has the unit `u`. The index `j` and `k` are unitless sample numbers.
///
/// # Float rule
/// `T` is `f32` or `f64` (the sealed trait `Float`). The sums run in `T` and are rounded in `T`: an `f32` call has the error of `f32` arithmetic, with no hidden `f64` step. Constants such as pi come from `f64` and are rounded to `T`.
///
/// # Errors
/// `x` empty or not finite; `out` of a different length from `x`. On an error `out` is unchanged: each check runs before the first write.
///
/// # Examples
/// ```
/// # fn main() -> Result<(), ricemath_spectral_core::Error> {
/// use ricemath_spectral_core::{hartley, Norm};
/// let mut out = [0.0_f64; 4];
/// hartley(&[1.0, 2.0, 3.0, 4.0], Norm::Backward, &mut out)?;
/// let want = [10.0, -4.0, -2.0, 0.0];
/// assert!(out.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-12));
/// # Ok(())
/// # }
/// ```
///
/// # References
///
/// method in docs/methods/trig.md#hartley
pub fn hartley<T: Float>(x: &[T], norm: Norm, out: &mut [T]) -> Result<(), Error> {
    check_trig(x, out)?;
    hartley_core(x, None, norm, false, out);
    Ok(())
}

/// Inverse of [`hartley`]: the same sum with the scale of the other direction.
///
/// # Units
/// The same as [`hartley`]: `out` has the unit of `x`.
///
/// # Float rule
/// `T` is `f32` or `f64` (the sealed trait `Float`). The sums run in `T` and are rounded in `T`: an `f32` call has the error of `f32` arithmetic, with no hidden `f64` step. Constants such as pi come from `f64` and are rounded to `T`.
///
/// # Errors
/// The same as [`hartley`]: `x` empty or not finite; `out` of a different length from `x`. On an error `out` is unchanged.
///
/// # Examples
/// ```
/// # fn main() -> Result<(), ricemath_spectral_core::Error> {
/// use ricemath_spectral_core::{hartley, inverse_hartley, Norm};
/// let x = [1.0_f64, 2.0, 3.0, 4.0];
/// let (mut y, mut back) = ([0.0; 4], [0.0; 4]);
/// hartley(&x, Norm::Backward, &mut y)?;
/// inverse_hartley(&y, Norm::Backward, &mut back)?;
/// assert!(back.iter().zip(x).all(|(a, b)| (a - b).abs() < 1e-12));
/// # Ok(())
/// # }
/// ```
///
/// # References
///
/// method in `docs/methods/trig.md#inverse_hartley`
pub fn inverse_hartley<T: Float>(x: &[T], norm: Norm, out: &mut [T]) -> Result<(), Error> {
    check_trig(x, out)?;
    hartley_core(x, None, norm, true, out);
    Ok(())
}

/// [`hartley`] with the exact standard uncertainty of each result.
///
/// # Units
/// `x` and `out` have the unit `u`. `std_dev` and `std_out` have the same unit `u`: one standard uncertainty for each sample.
///
/// # Float rule
/// `T` is `f32` or `f64` (the sealed trait `Float`). The sums run in `T` and are rounded in `T`: an `f32` call has the error of `f32` arithmetic, with no hidden `f64` step. Constants such as pi come from `f64` and are rounded to `T`.
///
/// # Uncertainty assumptions
/// The transform is linear, so `std_out[k]^2 = sum_j (std_dev[j] * (cos + sin))^2` is exact, not a first-order estimate. It assumes that the errors of the samples are independent (no covariance between samples). The scale of `norm` applies to `std_out` as to `out`. `std_dev` has one value for all samples or one for each sample. See the uncertainty rule in PLAN.md.
///
/// # Errors
/// The errors of [`hartley`]; `std_dev` of a wrong length or not finite and not negative; `std_out` of a different length from `x`. On an error `out` and `std_out` are unchanged.
///
/// # Examples
/// ```
/// # fn main() -> Result<(), ricemath_spectral_core::Error> {
/// use ricemath_spectral_core::{hartley_u, Norm};
/// let (mut out, mut sd) = ([0.0_f64; 2], [0.0_f64; 2]);
/// hartley_u(&[1.0, 2.0], &[0.5], Norm::Backward, &mut out, &mut sd)?;
/// // y = [x0 + x1, x0 - x1]; each uncertainty is 0.5 * sqrt(2).
/// assert!((out[0] - 3.0).abs() < 1e-12 && (out[1] + 1.0).abs() < 1e-12);
/// assert!(sd.iter().all(|s| (s - 0.5 * 2.0_f64.sqrt()).abs() < 1e-12));
/// # Ok(())
/// # }
/// ```
///
/// # References
///
/// same as `hartley`
pub fn hartley_u<T: Float>(
    x: &[T],
    std_dev: &[T],
    norm: Norm,
    out: &mut [T],
    std_out: &mut [T],
) -> Result<(), Error> {
    check_std_dev("std_dev", std_dev, x.len(), |s| [s, s])?;
    exact("std_out", x.len(), std_out.len())?;
    check_trig(x, out)?;
    hartley_core(x, None, norm, false, out);
    hartley_core(x, Some(std_dev), norm, false, std_out);
    no_nan(
        "hartley_u",
        std_out.iter().copied().chain(out.iter().copied()),
    )
}

fn check_mdct<T: Float>(
    n2: usize,
    window: &[T],
    x: &[T],
    out: &[T],
    x_name: &'static str,
    out_len: usize,
) -> Result<(), Error> {
    if n2 == 0 || n2 % 2 != 0 {
        return Err(Error::InvalidInput {
            name: x_name,
            reason: "length must be even and not zero",
        });
    }
    exact("window", n2, window.len())?;
    exact("out", out_len, out.len())?;
    finite(x_name, x)?;
    finite("window", window)
}

/// MDCT of a block of `2N` samples to `N` coefficients: `X[k] = sum_n window[n]*x[n]*cos(pi/N*(n+1/2+N/2)*(k+1/2))`.
///
/// The caller gives the window (length `2N`). With a Princen-Bradley window (`w[n]^2 + w[n+N]^2 = 1`) the blocks that [`imdct`] returns add up to the signal when they overlap by `N`.
///
/// # Units
/// `x` has the unit `u`; the window is unitless; `out` has the unit `u`.
///
/// # Float rule
/// `T` is `f32` or `f64` (the sealed trait `Float`). The sums run in `T` and are rounded in `T`: an `f32` call has the error of `f32` arithmetic, with no hidden `f64` step. Constants such as pi come from `f64` and are rounded to `T`.
///
/// # Errors
/// `x` of zero or odd length; `window` of a different length from `x`; `out` of a length other than `N`; a value not finite. On these errors `out` is unchanged. `Error::Overflow` (an index product that does not fit `usize`, only for a block of an impossible size) can leave `out` partly written.
///
/// # Examples
/// ```
/// # fn main() -> Result<(), ricemath_spectral_core::Error> {
/// use ricemath_spectral_core::mdct;
/// let mut out = [0.0_f64; 1];
/// mdct(&[1.0, 2.0], &[1.0, 1.0], &mut out)?;
/// assert!((out[0] + 2.0).abs() < 1e-12);
/// # Ok(())
/// # }
/// ```
///
/// # References
///
/// method in docs/methods/trig.md#mdct
pub fn mdct<T: Float>(x: &[T], window: &[T], out: &mut [T]) -> Result<(), Error> {
    check_mdct(x.len(), window, x, out, "x", x.len() / 2)?;
    let n = x.len() / 2;
    for (k, to) in out.iter_mut().enumerate() {
        let mut sum = T::ZERO;
        for (i, (v, w)) in x.iter().zip(window).enumerate() {
            let t = angle::<T>(2 * i + 1 + n, 2 * k + 1, 2 * n)?;
            sum = sum + *v * *w * t.cos();
        }
        *to = sum;
    }
    no_nan("mdct", out.iter().copied())
}

/// Inverse MDCT of `N` coefficients to a block of `2N` samples: `y[n] = 2/N * window[n] * sum_k X[k]*cos(pi/N*(n+1/2+N/2)*(k+1/2))`.
///
/// Add the blocks with an overlap of `N` samples (overlap-add) to get the signal back.
///
/// # Units
/// `x` has the unit `u`; the window is unitless; `out` has the unit `u`.
///
/// # Float rule
/// `T` is `f32` or `f64` (the sealed trait `Float`). The sums run in `T` and are rounded in `T`: an `f32` call has the error of `f32` arithmetic, with no hidden `f64` step. Constants such as pi come from `f64` and are rounded to `T`.
///
/// # Errors
/// `x` empty; `window` of a length other than `2N`; `out` of a length other than `2N`; a value not finite. On these errors `out` is unchanged. `Error::Overflow` can leave `out` partly written, as in [`mdct`].
///
/// # Examples
/// ```
/// # fn main() -> Result<(), ricemath_spectral_core::Error> {
/// use ricemath_spectral_core::imdct;
/// let mut out = [0.0_f64; 2];
/// imdct(&[-2.0], &[1.0, 1.0], &mut out)?;
/// assert!(out[0].abs() < 1e-12 && (out[1] - 4.0).abs() < 1e-12);
/// # Ok(())
/// # }
/// ```
///
/// # References
///
/// method in docs/methods/trig.md#imdct
pub fn imdct<T: Float>(x: &[T], window: &[T], out: &mut [T]) -> Result<(), Error> {
    let n = x.len();
    check_mdct(2 * n, window, x, out, "x", 2 * n)?;
    let scale = T::from_f64(2.0) / real::<T>(n);
    for (i, (to, w)) in out.iter_mut().zip(window).enumerate() {
        let mut sum = T::ZERO;
        for (k, v) in x.iter().enumerate() {
            let t = angle::<T>(2 * i + 1 + n, 2 * k + 1, 2 * n)?;
            sum = sum + *v * t.cos();
        }
        *to = sum * *w * scale;
    }
    no_nan("imdct", out.iter().copied())
}

/// Row of the Walsh matrix in natural order for the output position `s`.
fn row(s: usize, bits: u32, sequency: bool, inverse: bool) -> usize {
    if !sequency {
        return s;
    }
    let rev = |v: usize| {
        if bits == 0 {
            0
        } else {
            v.reverse_bits() >> (usize::BITS - bits)
        }
    };
    if inverse {
        let mut g = rev(s);
        let mut sh = g >> 1;
        while sh != 0 {
            g ^= sh;
            sh >>= 1;
        }
        g
    } else {
        rev(s ^ (s >> 1))
    }
}

fn wht_run<T: Float>(
    x: &[T],
    order: WalshOrder,
    norm: Norm,
    inverse: bool,
    out: &mut [T],
) -> Result<(), Error> {
    check_trig(x, out)?;
    let n = x.len();
    if !n.is_power_of_two() {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "length must be a power of two",
        });
    }
    let bits = n.trailing_zeros();
    let seq = order == WalshOrder::Sequency;
    out.copy_from_slice(x);
    // Sequency inverse: put the rows back to natural order first.
    if seq && inverse {
        permute(out, bits, true);
    }
    let mut h = 1;
    while h < n {
        for block in out.chunks_mut(2 * h) {
            let (lo, hi) = block.split_at_mut(h);
            for (p, q) in lo.iter_mut().zip(hi.iter_mut()) {
                let (a, b) = (*p, *q);
                *p = a + b;
                *q = a - b;
            }
        }
        h *= 2;
    }
    if seq && !inverse {
        permute(out, bits, false);
    }
    let sc = wht_scale::<T>(n, norm, inverse);
    for v in out.iter_mut() {
        *v = *v * sc;
    }
    Ok(())
}

fn wht_scale<T: Float>(n: usize, norm: Norm, inverse: bool) -> T {
    match (norm, inverse) {
        (Norm::Ortho, _) => T::ONE / real::<T>(n).sqrt(),
        (Norm::Backward, true) | (Norm::Forward, false) => T::ONE / real::<T>(n),
        _ => T::ONE,
    }
}

/// Every output of the Walsh-Hadamard transform has the same standard uncertainty: each matrix entry is plus or minus the scale.
fn wht_std<T: Float>(
    x_len: usize,
    std_dev: &[T],
    norm: Norm,
    inverse: bool,
    std_out: &mut [T],
) -> Result<(), Error> {
    check_std_dev("std_dev", std_dev, x_len, |s| [s, s])?;
    exact("std_out", x_len, std_out.len())?;
    let mut var = T::ZERO;
    for j in 0..x_len {
        let d = std_dev
            .get(j)
            .or(std_dev.first())
            .copied()
            .unwrap_or(T::ZERO);
        var = var + d * d;
    }
    let s = var.sqrt() * wht_scale::<T>(x_len, norm, inverse);
    for v in std_out {
        *v = s;
    }
    Ok(())
}

/// [`walsh_hadamard`] with the exact standard uncertainty of each result, for independent inputs.
///
/// # Units
/// `x` and `out` have the unit `u`. `std_dev` and `std_out` have the same unit `u`: one standard uncertainty for each sample, or one value for all (length 1).
///
/// # Errors
/// The errors of [`walsh_hadamard`], plus `std_dev` for an invalid value or length and `std_out` for a length different from `x`. Outputs are unchanged on input errors.
///
/// # How it fits
/// The values have the same bits as [`walsh_hadamard`]. The method is the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) of a linear map.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{walsh_hadamard_u, Norm, WalshOrder};
/// let (mut out, mut sd) = ([0.0; 4], [0.0; 4]);
/// walsh_hadamard_u(&[1.0, 2.0, 3.0, 4.0], &[0.5], WalshOrder::Natural, Norm::Backward, &mut out, &mut sd)?;
/// assert_eq!(out, [10.0, -2.0, -4.0, 0.0]);
/// assert_eq!(sd, [1.0; 4]);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// same as `walsh_hadamard`
pub fn walsh_hadamard_u<T: Float>(
    x: &[T],
    std_dev: &[T],
    order: WalshOrder,
    norm: Norm,
    out: &mut [T],
    std_out: &mut [T],
) -> Result<(), Error> {
    check_std_dev("std_dev", std_dev, x.len(), |s| [s, s])?;
    exact("std_out", x.len(), std_out.len())?;
    wht_run(x, order, norm, false, out)?;
    wht_std(x.len(), std_dev, norm, false, std_out)?;
    no_nan("walsh_hadamard_u", std_out.iter().copied())
}

/// [`inverse_walsh_hadamard`] with the exact standard uncertainty of each result, for independent inputs.
///
/// # Units
/// `x` and `out` have the unit `u`. `std_dev` and `std_out` have the same unit `u`: one standard uncertainty for each sample, or one value for all (length 1).
///
/// # Errors
/// The errors of [`inverse_walsh_hadamard`], plus `std_dev` for an invalid value or length and `std_out` for a length different from `x`. Outputs are unchanged on input errors.
///
/// # How it fits
/// The values have the same bits as [`inverse_walsh_hadamard`]. The method is the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) of a linear map.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::{inverse_walsh_hadamard_u, Norm, WalshOrder};
/// let (mut out, mut sd) = ([0.0; 4], [0.0; 4]);
/// inverse_walsh_hadamard_u(&[10.0, -2.0, -4.0, 0.0], &[0.0], WalshOrder::Natural, Norm::Backward, &mut out, &mut sd)?;
/// assert_eq!(out, [1.0, 2.0, 3.0, 4.0]);
/// assert_eq!(sd, [0.0; 4]);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// same as `inverse_walsh_hadamard`
pub fn inverse_walsh_hadamard_u<T: Float>(
    x: &[T],
    std_dev: &[T],
    order: WalshOrder,
    norm: Norm,
    out: &mut [T],
    std_out: &mut [T],
) -> Result<(), Error> {
    check_std_dev("std_dev", std_dev, x.len(), |s| [s, s])?;
    exact("std_out", x.len(), std_out.len())?;
    wht_run(x, order, norm, true, out)?;
    wht_std(x.len(), std_dev, norm, true, std_out)?;
    no_nan("inverse_walsh_hadamard_u", std_out.iter().copied())
}

/// [`mdct`] with the exact standard uncertainty of each coefficient, for independent inputs.
///
/// # Units
/// `x` and `out` have the unit `u`. `std_dev` and `std_out` have the same unit `u`: one standard uncertainty for each sample, or one value for all (length 1). `window` has no unit.
///
/// # Errors
/// The errors of [`mdct`], plus `std_dev` for an invalid value or length and `std_out` for a length different from `out`.
///
/// # How it fits
/// The values have the same bits as [`mdct`]. The method is the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) of a linear map.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::mdct_u;
/// let (mut out, mut sd) = ([0.0; 2], [1.0; 2]);
/// mdct_u(&[1.0, 2.0, 3.0, 4.0], &[0.0], &[1.0; 4], &mut out, &mut sd)?;
/// assert_eq!(sd, [0.0; 2]);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// same as `mdct`
pub fn mdct_u<T: Float>(
    x: &[T],
    std_dev: &[T],
    window: &[T],
    out: &mut [T],
    std_out: &mut [T],
) -> Result<(), Error> {
    check_std_dev("std_dev", std_dev, x.len(), |s| [s, s])?;
    exact("std_out", x.len() / 2, std_out.len())?;
    mdct(x, window, out)?;
    let n = x.len() / 2;
    for (k, to) in std_out.iter_mut().enumerate() {
        let mut var = T::ZERO;
        for (i, (_, w)) in x.iter().zip(window).enumerate() {
            let t = angle::<T>(2 * i + 1 + n, 2 * k + 1, 2 * n)?;
            let d = std_dev
                .get(i)
                .or(std_dev.first())
                .copied()
                .unwrap_or(T::ZERO)
                * *w
                * t.cos();
            var = var + d * d;
        }
        *to = var.sqrt();
    }
    no_nan("mdct_u", std_out.iter().copied())
}

/// [`imdct`] with the exact standard uncertainty of each sample, for independent inputs.
///
/// # Units
/// `x` and `out` have the unit `u`. `std_dev` and `std_out` have the same unit `u`: one standard uncertainty for each coefficient, or one value for all (length 1). `window` has no unit.
///
/// # Errors
/// The errors of [`imdct`], plus `std_dev` for an invalid value or length and `std_out` for a length different from `out`.
///
/// # How it fits
/// The values have the same bits as [`imdct`]. The method is the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) of a linear map.
///
/// # Examples
/// ```
/// use ricemath_spectral_core::imdct_u;
/// let (mut out, mut sd) = ([0.0; 4], [1.0; 4]);
/// imdct_u(&[1.0, 2.0], &[0.0], &[1.0; 4], &mut out, &mut sd)?;
/// assert_eq!(sd, [0.0; 4]);
/// # Ok::<(), ricemath_spectral_core::Error>(())
/// ```
///
/// # References
///
/// same as `imdct`
pub fn imdct_u<T: Float>(
    x: &[T],
    std_dev: &[T],
    window: &[T],
    out: &mut [T],
    std_out: &mut [T],
) -> Result<(), Error> {
    check_std_dev("std_dev", std_dev, x.len(), |s| [s, s])?;
    exact("std_out", 2 * x.len(), std_out.len())?;
    imdct(x, window, out)?;
    let n = x.len();
    let scale = T::from_f64(2.0) / real::<T>(n);
    for (i, (to, w)) in std_out.iter_mut().zip(window).enumerate() {
        let mut var = T::ZERO;
        for k in 0..n {
            let t = angle::<T>(2 * i + 1 + n, 2 * k + 1, 2 * n)?;
            let d = std_dev
                .get(k)
                .or(std_dev.first())
                .copied()
                .unwrap_or(T::ZERO)
                * t.cos();
            var = var + d * d;
        }
        *to = var.sqrt() * (*w * *w).sqrt() * scale;
    }
    no_nan("imdct_u", std_out.iter().copied())
}

/// Gathers `out[s] = out[row(s)]` in place by following the cycles.
fn permute<T: Float>(out: &mut [T], bits: u32, inverse: bool) {
    let r = |s| row(s, bits, true, inverse);
    for i in 0..out.len() {
        let mut j = r(i);
        while j > i {
            j = r(j);
        }
        if j < i {
            continue;
        }
        let mut cur = i;
        loop {
            let next = r(cur);
            if next == i {
                break;
            }
            out.swap(cur, next);
            cur = next;
        }
    }
}

/// Walsh-Hadamard transform, `y[k] = sum_j (-1)^popcount(j & k) * x[j]` in natural order, for a length that is a power of two.
///
/// In sequency order the rows are sorted by their number of sign changes. Backward norm: no scale. Forward norm: scale `1/n`. Ortho norm: scale `1/sqrt(n)`.
///
/// # Units
/// `x` has the unit `u`; `out` has the unit `u`.
///
/// # Float rule
/// `T` is `f32` or `f64` (the sealed trait `Float`). The sums run in `T` and are rounded in `T`: an `f32` call has the error of `f32` arithmetic, with no hidden `f64` step. The sums use only additions and subtractions, so for integer-valued input that fits the mantissa the result is exact.
///
/// # Errors
/// `x` empty, not finite, or of a length that is not a power of two; `out` of a different length from `x`. On an error `out` is unchanged: each check runs before the first write.
///
/// # Examples
/// ```
/// # fn main() -> Result<(), ricemath_spectral_core::Error> {
/// use ricemath_spectral_core::{walsh_hadamard, Norm, WalshOrder};
/// let mut out = [0.0_f64; 4];
/// walsh_hadamard(&[1.0, 2.0, 3.0, 4.0], WalshOrder::Natural, Norm::Backward, &mut out)?;
/// assert_eq!(out, [10.0, -2.0, -4.0, 0.0]);
/// # Ok(())
/// # }
/// ```
///
/// # References
///
/// method in `docs/methods/trig.md#walsh_hadamard`
pub fn walsh_hadamard<T: Float>(
    x: &[T],
    order: WalshOrder,
    norm: Norm,
    out: &mut [T],
) -> Result<(), Error> {
    wht_run(x, order, norm, false, out)
}

/// Inverse of [`walsh_hadamard`] for the same `order` and `norm`.
///
/// # Units
/// `x` and `out` have the same unit `u`.
///
/// # Float rule
/// `T` is `f32` or `f64` (the sealed trait `Float`). The sums run in `T` and are rounded in `T`: an `f32` call has the error of `f32` arithmetic, with no hidden `f64` step. The sums use only additions and subtractions; a scale of `1/n` with `n` a power of two is exact.
///
/// # Errors
/// The same as [`walsh_hadamard`]. On an error `out` is unchanged.
///
/// # Examples
/// ```
/// # fn main() -> Result<(), ricemath_spectral_core::Error> {
/// use ricemath_spectral_core::{inverse_walsh_hadamard, Norm, WalshOrder};
/// let mut out = [0.0_f64; 4];
/// inverse_walsh_hadamard(&[10.0, -2.0, -4.0, 0.0], WalshOrder::Natural, Norm::Backward, &mut out)?;
/// assert_eq!(out, [1.0, 2.0, 3.0, 4.0]);
/// # Ok(())
/// # }
/// ```
///
/// # References
///
/// method in `docs/methods/trig.md#inverse_walsh_hadamard`
pub fn inverse_walsh_hadamard<T: Float>(
    x: &[T],
    order: WalshOrder,
    norm: Norm,
    out: &mut [T],
) -> Result<(), Error> {
    wht_run(x, order, norm, true, out)
}
