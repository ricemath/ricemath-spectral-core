//! Cosine and sine transforms of types V to VIII, the Hartley transform, the MDCT and the Walsh-Hadamard transform, each from its defining sum.

use crate::dft::{check_std_dev, real};
use crate::{Error, Float, Norm};

/// The cosine and sine transforms of types V to VIII.
///
/// With `M = 2n-1` (types V to VII of the cosine, and the sine type VIII) or `M = 2n+1` (the cosine type VIII and the sine types V to VII), and `0 <= j,k < n`, each result is `y[k] = sum_j x[j] * f(2*pi*(j+a+p)*(k+b+q)/M)`. `f` is cosine or sine. The offsets are `(a,b,p,q)`: type V `(0,0,0,0)`, VI `(1/2,0,0,0)`, VII `(0,1/2,0,0)`, VIII `(1/2,1/2,0,0)`. The sine types use `p=1` where `a=0` and `q=1` where `b=0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrigKind {
    /// Cosine type V.
    Dct5,
    /// Cosine type VI.
    Dct6,
    /// Cosine type VII.
    Dct7,
    /// Cosine type VIII.
    Dct8,
    /// Sine type V.
    Dst5,
    /// Sine type VI.
    Dst6,
    /// Sine type VII.
    Dst7,
    /// Sine type VIII.
    Dst8,
}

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
    inverse: TrigKind,
    half: [bool; 4],
}

fn spec(kind: TrigKind) -> Spec {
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
    use TrigKind::{Dct5, Dct6, Dct7, Dct8, Dst5, Dst6, Dst7, Dst8};
    match kind {
        Dct5 => s(0, 0, 0, 0, false, false, Dct5, [true, false, true, false]),
        Dct6 => s(1, 0, 0, 0, false, false, Dct7, [true, false, false, true]),
        Dct7 => s(0, 1, 0, 0, false, false, Dct6, [false, true, true, false]),
        Dct8 => s(1, 1, 0, 0, false, true, Dct8, [false; 4]),
        Dst5 => s(0, 0, 1, 1, true, true, Dst5, [false; 4]),
        Dst6 => s(1, 0, 0, 1, true, true, Dst7, [false; 4]),
        Dst7 => s(0, 1, 1, 0, true, true, Dst6, [false; 4]),
        Dst8 => s(1, 1, 0, 0, true, false, Dst8, [false, true, false, true]),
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
    kind: TrigKind,
    norm: Norm,
    inverse: bool,
    half: [bool; 4],
    out: &mut [T],
) -> Result<(), Error> {
    let n = x.len();
    let sp = spec(kind);
    let m = if sp.long { 2 * n + 1 } else { 2 * n - 1 };
    let w = |i: usize, first: bool, last: bool| -> T {
        let h = (i == 0 && first) as u8 + (i + 1 == n && last) as u8;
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
    kind: TrigKind,
    norm: Norm,
    inverse: bool,
    out: &mut [T],
) -> Result<(), Error> {
    check_trig(x, out)?;
    let half = spec(kind).half;
    let kind = if inverse { spec(kind).inverse } else { kind };
    trig_core(x, None, kind, norm, inverse, half, out)
}

/// Cosine or sine transform of type V to VIII by the defining sum.
///
/// Backward norm: no scale. Forward norm: scale `4/M`. Ortho norm: scale `2/sqrt(M)` in both directions. The cost is `n^2`.
///
/// # Errors
/// `x` empty or not finite; `out` of a different length from `x`.
pub fn trig_transform<T: Float>(
    x: &[T],
    kind: TrigKind,
    norm: Norm,
    out: &mut [T],
) -> Result<(), Error> {
    trig_run(x, kind, norm, false, out)
}

/// Inverse of [`trig_transform`]: types V and VIII are their own inverse and types VI and VII swap, each with edge weights of one half. Use the same `kind` and `norm`.
///
/// # Errors
/// The same as [`trig_transform`].
pub fn inverse_trig_transform<T: Float>(
    x: &[T],
    kind: TrigKind,
    norm: Norm,
    out: &mut [T],
) -> Result<(), Error> {
    trig_run(x, kind, norm, true, out)
}

/// [`trig_transform`] with the exact standard uncertainty of each result for independent sample errors. `std_dev` has one value or one per sample.
///
/// # Errors
/// The errors of [`trig_transform`]; `std_dev` of a wrong length or not finite and not negative; `std_out` of a different length from `x`.
pub fn trig_transform_u<T: Float>(
    x: &[T],
    std_dev: &[T],
    kind: TrigKind,
    norm: Norm,
    out: &mut [T],
    std_out: &mut [T],
) -> Result<(), Error> {
    check_std_dev("std_dev", std_dev, x.len(), |s| [s, s])?;
    exact("std_out", x.len(), std_out.len())?;
    trig_run(x, kind, norm, false, out)?;
    trig_core(x, Some(std_dev), kind, norm, false, [false; 4], std_out)
}

fn hartley_core<T: Float>(
    x: &[T],
    sd: Option<&[T]>,
    norm: Norm,
    inverse: bool,
    out: &mut [T],
) -> Result<(), Error> {
    let n = x.len();
    let sc = match (norm, inverse) {
        (Norm::Ortho, _) => T::ONE / real::<T>(n).sqrt(),
        (Norm::Backward, true) | (Norm::Forward, false) => T::ONE / real::<T>(n),
        _ => T::ONE,
    };
    for (k, to) in out.iter_mut().enumerate() {
        let (mut sum, mut var) = (T::ZERO, T::ZERO);
        for (j, v) in x.iter().enumerate() {
            let t = T::from_f64(core::f64::consts::PI) * real::<T>(2 * ((j * k) % n))
                / real::<T>(n);
            let (s, c) = t.sin_cos();
            sum = sum + *v * (c + s);
            if let Some(sd) = sd {
                let d = sd.get(j).or(sd.first()).copied().unwrap_or(T::ZERO) * (c + s);
                var = var + d * d;
            }
        }
        *to = if sd.is_some() { var.sqrt() } else { sum } * sc;
    }
    Ok(())
}

/// Discrete Hartley transform, `y[k] = sum_j x[j] * (cos(2*pi*j*k/n) + sin(2*pi*j*k/n))`, by the defining sum.
///
/// Backward norm: no scale. Forward norm: scale `1/n`. Ortho norm: scale `1/sqrt(n)`. The transform is its own inverse up to the scale. The cost is `n^2`.
///
/// # Errors
/// `x` empty or not finite; `out` of a different length from `x`.
pub fn hartley<T: Float>(x: &[T], norm: Norm, out: &mut [T]) -> Result<(), Error> {
    check_trig(x, out)?;
    hartley_core(x, None, norm, false, out)
}

/// Inverse of [`hartley`]: the same sum with the scale of the other direction.
///
/// # Errors
/// The same as [`hartley`].
pub fn inverse_hartley<T: Float>(x: &[T], norm: Norm, out: &mut [T]) -> Result<(), Error> {
    check_trig(x, out)?;
    hartley_core(x, None, norm, true, out)
}

/// [`hartley`] with the exact standard uncertainty of each result.
///
/// # Errors
/// The errors of [`hartley`]; `std_dev` of a wrong length or not finite and not negative; `std_out` of a different length from `x`.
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
    hartley_core(x, None, norm, false, out)?;
    hartley_core(x, Some(std_dev), norm, false, std_out)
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
/// # Errors
/// `x` of zero or odd length; `window` of a different length from `x`; `out` of a length other than `N`; a value not finite.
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
    Ok(())
}

/// Inverse MDCT of `N` coefficients to a block of `2N` samples: `y[n] = 2/N * window[n] * sum_k X[k]*cos(pi/N*(n+1/2+N/2)*(k+1/2))`.
///
/// Add the blocks with an overlap of `N` samples (overlap-add) to get the signal back.
///
/// # Errors
/// `x` empty; `window` of a length other than `2N`; `out` of a length other than `2N`; a value not finite.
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
    Ok(())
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
        for i in (0..n).step_by(2 * h) {
            for j in i..i + h {
                let (a, b) = (out[j], out[j + h]);
                out[j] = a + b;
                out[j + h] = a - b;
            }
        }
        h *= 2;
    }
    if seq && !inverse {
        permute(out, bits, false);
    }
    let sc = match (norm, inverse) {
        (Norm::Ortho, _) => T::ONE / real::<T>(n).sqrt(),
        (Norm::Backward, true) | (Norm::Forward, false) => T::ONE / real::<T>(n),
        _ => T::ONE,
    };
    for v in out.iter_mut() {
        *v = *v * sc;
    }
    Ok(())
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
        let first = out[i];
        let mut cur = i;
        loop {
            let next = r(cur);
            if next == i {
                out[cur] = first;
                break;
            }
            out[cur] = out[next];
            cur = next;
        }
    }
}

/// Walsh-Hadamard transform, `y[k] = sum_j (-1)^popcount(j & k) * x[j]` in natural order, for a length that is a power of two.
///
/// In sequency order the rows are sorted by their number of sign changes. Backward norm: no scale. Forward norm: scale `1/n`. Ortho norm: scale `1/sqrt(n)`.
///
/// # Errors
/// `x` empty, not finite, or of a length that is not a power of two; `out` of a different length from `x`.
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
/// # Errors
/// The same as [`walsh_hadamard`].
pub fn inverse_walsh_hadamard<T: Float>(
    x: &[T],
    order: WalshOrder,
    norm: Norm,
    out: &mut [T],
) -> Result<(), Error> {
    wht_run(x, order, norm, true, out)
}
