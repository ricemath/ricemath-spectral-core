//! The steps of the fast transform: radix 2, 3 and 5, and Bluestein's method for other lengths.

use crate::dft::{real, unit};
use crate::{Complex, Direction, Error, Float};

/// The samples of a transform: item `i` is `get(offset + i * stride)`.
pub(crate) struct Source<'a, T> {
    get: &'a dyn Fn(usize) -> Complex<T>,
    offset: usize,
    stride: usize,
}

impl<'a, T: Float> Source<'a, T> {
    /// A source that reads every sample of `get`.
    pub(crate) fn new(get: &'a dyn Fn(usize) -> Complex<T>) -> Self {
        Self {
            get,
            offset: 0,
            stride: 1,
        }
    }

    /// Sample `i`.
    fn at(&self, i: usize) -> Complex<T> {
        (self.get)(self.offset + i * self.stride)
    }
}

/// `e^(-+2 pi i index / n)`, exact at multiples of a quarter turn.
pub(crate) fn root<T: Float>(index: usize, n: usize, direction: Direction) -> Complex<T> {
    let (zero, one) = (T::ZERO, T::ONE);
    let side = match direction {
        Direction::Forward => -one,
        Direction::Inverse => one,
    };
    let four = index.checked_mul(4);
    if index == 0 {
        Complex::new(one, zero)
    } else if index.checked_mul(2) == Some(n) {
        Complex::new(-one, zero)
    } else if four == Some(n) {
        Complex::new(zero, side)
    } else if four.is_some_and(|v| v / 3 == n && v % 3 == 0) {
        Complex::new(zero, -side)
    } else {
        unit(index, n, direction)
    }
}

/// True when `n` has no prime factor above 5.
pub(crate) fn is_smooth(n: usize) -> bool {
    let mut rest = n;
    for p in [2, 3, 5] {
        while rest > 1 && rest % p == 0 {
            rest /= p;
        }
    }
    rest <= 1
}

/// The radix of the first step for a length with factors 2, 3 and 5.
fn radix(n: usize) -> usize {
    [2, 3, 5].into_iter().find(|p| n % p == 0).unwrap_or(1)
}

/// The length of the power of two that Bluestein's method uses, or `None` when it does not fit.
pub(crate) fn bluestein_len(n: usize) -> Option<usize> {
    n.checked_mul(2)?
        .checked_sub(1)?
        .checked_next_power_of_two()
}

/// Fills `table` with the `n` roots `root(i, n, direction)`. `table` has length `n`.
pub(crate) fn fill_roots<T: Float>(table: &mut [Complex<T>], direction: Direction) {
    let n = table.len();
    for (i, slot) in table.iter_mut().enumerate() {
        *slot = root(i, n, direction);
    }
}

/// The transform, not scaled, of a length with factors 2, 3 and 5. `out` has length `n`.
/// `table` holds `fill_roots` of length `n` for the same direction. The value of
/// `root(i, k, direction)` for a divisor `k` of `n` is the table item `i * n / k`: the same
/// fraction gives the same bits.
pub(crate) fn smooth<T: Float>(
    src: &Source<'_, T>,
    n: usize,
    out: &mut [Complex<T>],
    table: &[Complex<T>],
) {
    smooth_level(src, n, out, table, 1);
}

/// One level of [`smooth`]; `step` is the table length divided by `n`.
fn smooth_level<T: Float>(
    src: &Source<'_, T>,
    n: usize,
    out: &mut [Complex<T>],
    table: &[Complex<T>],
    step: usize,
) {
    let r = radix(n);
    if r == 1 {
        if let Some(o) = out.first_mut() {
            *o = src.at(0);
        }
        return;
    }
    let m = n / r;
    for (j, part) in out.chunks_exact_mut(m).enumerate() {
        let sub = Source {
            get: src.get,
            offset: src.offset + j * src.stride,
            stride: src.stride * r,
        };
        smooth_level(&sub, m, part, table, step * r);
    }
    combine(out, m, r, table, step);
}

/// The butterflies that join `r` transforms of length `m`.
fn combine<T: Float>(out: &mut [Complex<T>], m: usize, r: usize, table: &[Complex<T>], step: usize) {
    let n = m * r;
    let at = |index: usize| table.get(index).copied().unwrap_or(Complex::ZERO);
    for k in 0..m {
        let mut t = [Complex::ZERO; 5];
        for (j, slot) in t.iter_mut().enumerate().take(r) {
            let v = out.get(j * m + k).copied().unwrap_or(Complex::ZERO);
            *slot = v * at(((j * k) % n) * step);
        }
        for q in 0..r {
            let mut sum = Complex::ZERO;
            for (j, v) in t.iter().enumerate().take(r) {
                sum = sum + *v * at(((j * q) % r) * m * step);
            }
            if let Some(o) = out.get_mut(q * m + k) {
                *o = sum;
            }
        }
    }
}

/// The chirp `e^(-+i pi j^2 / n)`; `j^2` is reduced modulo `2 n` first.
fn chirp<T: Float>(j: usize, n: usize, direction: Direction) -> Complex<T> {
    let wide = u64::try_from(j).unwrap_or(0);
    let period = u64::try_from(2 * n).unwrap_or(1);
    let index = usize::try_from(wide * wide % period).unwrap_or(0);
    root(index, 2 * n, direction)
}

/// The opposite direction.
fn flip(direction: Direction) -> Direction {
    match direction {
        Direction::Forward => Direction::Inverse,
        Direction::Inverse => Direction::Forward,
    }
}

/// The transform, not scaled, of any length by Bluestein's method. `work` has `4 m` items, with
/// `m` from [`bluestein_len`].
pub(crate) fn bluestein<T: Float>(
    src: &Source<'_, T>,
    n: usize,
    direction: Direction,
    out: &mut [Complex<T>],
    work: &mut [Complex<T>],
) -> Result<(), Error> {
    let short = Error::Length {
        name: "scratch",
        expected: bluestein_len(n).map_or(usize::MAX, |m| m.saturating_mul(4)),
        found: work.len(),
    };
    let m = bluestein_len(n).ok_or(short)?;
    let (p, rest) = work.split_at_mut_checked(m).ok_or(short)?;
    let (q, rest) = rest.split_at_mut_checked(m).ok_or(short)?;
    let (r, table) = rest.split_at_mut_checked(m).ok_or(short)?;
    let table = table.get_mut(..m).ok_or(short)?;
    for (j, v) in p.iter_mut().enumerate() {
        *v = if j < n {
            src.at(j) * chirp(j, n, direction)
        } else {
            Complex::ZERO
        };
    }
    let get = |i: usize| p.get(i).copied().unwrap_or(Complex::ZERO);
    fill_roots(table, direction);
    smooth(&Source::new(&get), m, q, table);
    p.fill(Complex::ZERO);
    for j in 0..n {
        let c = chirp::<T>(j, n, direction);
        let c = Complex::new(c.re, -c.im);
        if let Some(v) = p.get_mut(j) {
            *v = c;
        }
        if let Some(v) = p.get_mut((m - j) % m) {
            *v = c;
        }
    }
    let get = |i: usize| p.get(i).copied().unwrap_or(Complex::ZERO);
    smooth(&Source::new(&get), m, r, table);
    for (a, b) in q.iter_mut().zip(r.iter()) {
        *a = *a * *b;
    }
    let get = |i: usize| q.get(i).copied().unwrap_or(Complex::ZERO);
    fill_roots(table, flip(direction));
    smooth(&Source::new(&get), m, p, table);
    let scale = Complex::new(T::ONE / real(m), T::ZERO);
    for (k, (to, v)) in out.iter_mut().zip(p.iter()).enumerate() {
        *to = *v * scale * chirp(k, n, direction);
    }
    Ok(())
}
