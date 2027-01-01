//! The C library of `ricemath-spectral-core`. Each public function of the Rust crate has an export
//! `rm_spectralcore_<name>` for `f64` and `rm_spectralcore_<name>_f32` for `f32`. The header is
//! `include/ricemath_spectral_core.h`; `tools/gen_capi.py` writes it.
//!
//! This crate uses `unsafe` only at the C boundary: the functions `ro`, `rw` and `store`, and the
//! `unsafe extern "C"` exports. No state is global, nothing is allocated for a call, and a panic
//! never leaves an export.

use core::panic::AssertUnwindSafe;
use std::io::Write;
use std::panic::catch_unwind;

use ricemath_spectral_core::{
    AxisKind, Complex, ComplexVariance, Direction, Error, Norm, Polar, RealKind, WalshOrder,
    dft_direct, dft_direct_u, fft, fft_batch, fft_batch_scratch_len, fft_batch_u, fft_scratch_len,
    fft_u, fftfreq, fftn, fftn_scratch_len, fftn_u, fftshift, hartley, hartley_u, ifftshift, imdct,
    inverse_hartley, inverse_real_transform, inverse_walsh_hadamard, irfft, irfft_u, irfftn,
    irfftn_scratch_len, irfftn_u, mdct, next_fast_len, polar, real_scratch_len, real_transform,
    real_transform_u, rfft, rfft_u, rfftfreq, rfftn, rfftn_scratch_len, rfftn_u, transform_axes,
    transform_axes_scratch_len, transform_axes_u, walsh_hadamard,
};

mod number;
pub use number::Ratio;
use number::{fill_numbers, ratio_real};
use ricemath_spectral_core::ExactNumber;

#[path = "generated/number_forms.rs"]
mod number_forms;
pub use number_forms::*;

/// Success.
pub const STATUS_OK: i32 = 0;
/// An argument breaks an input rule.
pub const STATUS_INVALID_INPUT: i32 = 1;
/// A slice has the wrong length.
pub const STATUS_LENGTH: i32 = 2;
/// A result does not fit in its type.
pub const STATUS_OVERFLOW: i32 = 3;
/// A pointer is null.
pub const STATUS_NULL_POINTER: i32 = 4;
/// Any other failure.
pub const STATUS_INTERNAL: i32 = 5;

/// The most axes of a call that takes a list of axis kinds.
pub const MAX_AXES: usize = 32;

/// The detail of an error: the kind, the argument name and the reason, as C strings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Detail {
    /// The status code of the call.
    pub kind: i32,
    /// The name of the argument, ended by a zero byte.
    pub argument: [u8; 32],
    /// The reason, ended by a zero byte.
    pub reason: [u8; 64],
}

enum Fail {
    Null(&'static str),
    Lib(Error),
    Panic,
}

impl From<Error> for Fail {
    fn from(e: Error) -> Self {
        Self::Lib(e)
    }
}

/// A read-only slice from a pointer and a length. A length of 0 needs no pointer.
fn ro<'a, E>(p: *const E, n: usize, name: &'static str) -> Result<&'a [E], Fail> {
    if n == 0 {
        return Ok(&[]);
    }
    if p.is_null() {
        return Err(Fail::Null(name));
    }
    if !p.is_aligned() {
        return Err(Fail::Lib(Error::InvalidInput {
            name,
            reason: "pointer is not aligned",
        }));
    }
    // SAFETY: the export that calls this has the contract that `p` points to `n` readable items
    // that nothing writes during the call; null and alignment are checked above.
    Ok(unsafe { core::slice::from_raw_parts(p, n) })
}

/// A writable slice from a pointer and a length. A length of 0 needs no pointer.
fn rw<'a, E>(p: *mut E, n: usize, name: &'static str) -> Result<&'a mut [E], Fail> {
    if n == 0 {
        return Ok(&mut []);
    }
    if p.is_null() {
        return Err(Fail::Null(name));
    }
    if !p.is_aligned() {
        return Err(Fail::Lib(Error::InvalidInput {
            name,
            reason: "pointer is not aligned",
        }));
    }
    // SAFETY: the export that calls this has the contract that `p` points to `n` writable items
    // that no other argument overlaps; null and alignment are checked above.
    Ok(unsafe { core::slice::from_raw_parts_mut(p, n) })
}

fn put(dst: &mut [u8], text: &str) {
    dst.fill(0);
    let room = dst.len().saturating_sub(1);
    for (d, b) in dst.iter_mut().zip(text.bytes().take(room)) {
        *d = b;
    }
}

fn detail_of(fail: &Fail) -> Detail {
    let mut d = Detail {
        kind: STATUS_INTERNAL,
        argument: [0; 32],
        reason: [0; 64],
    };
    match fail {
        Fail::Null(name) => {
            d.kind = STATUS_NULL_POINTER;
            put(&mut d.argument, name);
            put(&mut d.reason, "pointer is null");
        }
        Fail::Panic => put(&mut d.reason, "internal error"),
        Fail::Lib(Error::InvalidInput { name, reason }) => {
            d.kind = STATUS_INVALID_INPUT;
            put(&mut d.argument, name);
            put(&mut d.reason, reason);
        }
        Fail::Lib(Error::Length {
            name,
            expected,
            found,
        }) => {
            d.kind = STATUS_LENGTH;
            put(&mut d.argument, name);
            if let Some((_, head)) = d.reason.split_last_mut() {
                let mut w: &mut [u8] = head;
                // A text that is too long is cut: the reason is for people.
                let _ = write!(w, "length {found}, expected {expected}");
            }
        }
        Fail::Lib(Error::Overflow { function }) => {
            d.kind = STATUS_OVERFLOW;
            put(&mut d.argument, function);
            put(&mut d.reason, "the value does not fit");
        }
        Fail::Lib(_) => put(&mut d.reason, "the writer reported an error"),
    }
    d
}

fn store(detail: *mut Detail, value: Detail) {
    if !detail.is_null() && detail.is_aligned() {
        // SAFETY: the export that calls this has the contract that a non-null `detail` points to
        // one writable `Detail`; alignment is checked above.
        unsafe { *detail = value };
    }
}

/// Runs `f`, keeps a panic inside, fills `detail` and gives the status.
fn finish(detail: *mut Detail, f: impl FnOnce() -> Result<(), Fail>) -> i32 {
    let result = catch_unwind(AssertUnwindSafe(f)).unwrap_or(Err(Fail::Panic));
    match result {
        Ok(()) => {
            store(
                detail,
                Detail {
                    kind: STATUS_OK,
                    argument: [0; 32],
                    reason: [0; 64],
                },
            );
            STATUS_OK
        }
        Err(fail) => {
            let d = detail_of(&fail);
            store(detail, d);
            d.kind
        }
    }
}

fn bad(name: &'static str, reason: &'static str) -> Fail {
    Fail::Lib(Error::InvalidInput { name, reason })
}

fn direction_of(v: i32) -> Result<Direction, Fail> {
    match v {
        0 => Ok(Direction::Forward),
        1 => Ok(Direction::Inverse),
        _ => Err(bad("direction", "must be 0 (forward) or 1 (inverse)")),
    }
}

fn norm_of(v: i32) -> Result<Norm, Fail> {
    match v {
        0 => Ok(Norm::Backward),
        1 => Ok(Norm::Ortho),
        2 => Ok(Norm::Forward),
        _ => Err(bad(
            "norm",
            "must be 0 (backward), 1 (ortho) or 2 (forward)",
        )),
    }
}

fn kind_of(v: i32) -> Result<RealKind, Fail> {
    Ok(match v {
        0 => RealKind::Dct1,
        1 => RealKind::Dct2,
        2 => RealKind::Dct3,
        3 => RealKind::Dct4,
        4 => RealKind::Dst1,
        5 => RealKind::Dst2,
        6 => RealKind::Dst3,
        7 => RealKind::Dst4,
        8 => RealKind::Dct5,
        9 => RealKind::Dct6,
        10 => RealKind::Dct7,
        11 => RealKind::Dct8,
        12 => RealKind::Dst5,
        13 => RealKind::Dst6,
        14 => RealKind::Dst7,
        15 => RealKind::Dst8,
        _ => return Err(bad("kind", "must be from 0 (dct1) to 15 (dst8)")),
    })
}

fn order_of(v: i32) -> Result<WalshOrder, Fail> {
    match v {
        0 => Ok(WalshOrder::Natural),
        1 => Ok(WalshOrder::Sequency),
        _ => Err(bad("order", "must be 0 (natural) or 1 (sequency)")),
    }
}

fn axis_of(v: i32) -> Result<AxisKind, Fail> {
    match v {
        0 => Ok(AxisKind::None),
        1 => Ok(AxisKind::Fourier(Direction::Forward)),
        2 => Ok(AxisKind::Fourier(Direction::Inverse)),
        3..=10 => Ok(AxisKind::Real(kind_of(v - 3)?)),
        _ => Err(bad("kinds", "each item must be from 0 to 10")),
    }
}

/// Decodes a list of axis kinds into a fixed array; no allocation.
fn axes_of(p: *const i32, n: usize) -> Result<([AxisKind; MAX_AXES], usize), Fail> {
    let list = ro(p, n, "kinds")?;
    if n > MAX_AXES {
        return Err(Fail::Lib(Error::Length {
            name: "kinds",
            expected: MAX_AXES,
            found: n,
        }));
    }
    let mut out = [AxisKind::None; MAX_AXES];
    for (o, v) in out.iter_mut().zip(list) {
        *o = axis_of(*v)?;
    }
    Ok((out, n))
}

/// Defines `$n64` (for `f64`) and `$n32` (for `f32`). In the body `T` is the float, `C` the
/// complex number and `V` the variance of a complex number.
macro_rules! export {
    ($n64:ident, $n32:ident, ($($a:ident: $ty:ty),* $(,)?) $body:block) => {
        export!(@one $n64, f64, ($($a: $ty),*) $body);
        export!(@one $n32, f32, ($($a: $ty),*) $body);
    };
    (@one $n:ident, $f:ty, ($($a:ident: $ty:ty),*) $body:block) => {
        mod $n {
            use super::*;
            type T = $f;
            type C = Complex<$f>;
            type V = ComplexVariance<$f>;
            // Keeps the three aliases in use in an export that needs only some of them.
            const _: Option<(T, C, V)> = None;

            /// An export of the C library: see `docs/c-api.md` for the arguments.
            ///
            /// # Safety
            /// Each pointer is null only when its length is 0, or points to as many items as its
            /// length says. An output does not overlap another argument. `detail` is null or
            /// points to one `Detail`.
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn $n($($a: $ty,)* detail: *mut Detail) -> i32 {
                finish(detail, || $body)
            }
        }
        pub use $n::$n;
    };
}

export!(rm_spectralcore_dft_direct, rm_spectralcore_dft_direct_f32,
    (x: *const C, x_len: usize, direction: i32, norm: i32, out: *mut C, out_len: usize) {
    let (x, out) = (ro(x, x_len, "x")?, rw(out, out_len, "out")?);
    dft_direct::<T>(x, direction_of(direction)?, norm_of(norm)?, out)?;
    Ok(())
});

export!(rm_spectralcore_dft_direct_u, rm_spectralcore_dft_direct_u_f32,
    (x: *const C, x_len: usize, std_dev: *const C, std_dev_len: usize, direction: i32, norm: i32,
     out: *mut C, out_len: usize, variance: *mut V, variance_len: usize) {
    let (x, s) = (ro(x, x_len, "x")?, ro(std_dev, std_dev_len, "std_dev")?);
    let (out, var) = (rw(out, out_len, "out")?, rw(variance, variance_len, "variance")?);
    dft_direct_u::<T>(x, s, direction_of(direction)?, norm_of(norm)?, out, var)?;
    Ok(())
});

export!(rm_spectralcore_fft, rm_spectralcore_fft_f32,
    (x: *const C, x_len: usize, direction: i32, norm: i32, out: *mut C, out_len: usize,
     scratch: *mut C, scratch_len: usize) {
    let (x, out) = (ro(x, x_len, "x")?, rw(out, out_len, "out")?);
    let scratch = rw(scratch, scratch_len, "scratch")?;
    fft::<T>(x, direction_of(direction)?, norm_of(norm)?, out, scratch)?;
    Ok(())
});

export!(rm_spectralcore_fft_u, rm_spectralcore_fft_u_f32,
    (x: *const C, x_len: usize, std_dev: *const C, std_dev_len: usize, direction: i32, norm: i32,
     out: *mut C, out_len: usize, variance: *mut V, variance_len: usize,
     scratch: *mut C, scratch_len: usize) {
    let (x, s) = (ro(x, x_len, "x")?, ro(std_dev, std_dev_len, "std_dev")?);
    let (out, var) = (rw(out, out_len, "out")?, rw(variance, variance_len, "variance")?);
    let scratch = rw(scratch, scratch_len, "scratch")?;
    fft_u::<T>(x, s, direction_of(direction)?, norm_of(norm)?, out, var, scratch)?;
    Ok(())
});

export!(rm_spectralcore_rfft, rm_spectralcore_rfft_f32,
    (x: *const T, x_len: usize, norm: i32, out: *mut C, out_len: usize,
     scratch: *mut C, scratch_len: usize) {
    let (x, out) = (ro(x, x_len, "x")?, rw(out, out_len, "out")?);
    let scratch = rw(scratch, scratch_len, "scratch")?;
    rfft::<T>(x, norm_of(norm)?, out, scratch)?;
    Ok(())
});

export!(rm_spectralcore_rfft_u, rm_spectralcore_rfft_u_f32,
    (x: *const T, x_len: usize, std_dev: *const T, std_dev_len: usize, norm: i32,
     out: *mut C, out_len: usize, variance: *mut V, variance_len: usize,
     scratch: *mut C, scratch_len: usize) {
    let (x, s) = (ro(x, x_len, "x")?, ro(std_dev, std_dev_len, "std_dev")?);
    let (out, var) = (rw(out, out_len, "out")?, rw(variance, variance_len, "variance")?);
    let scratch = rw(scratch, scratch_len, "scratch")?;
    rfft_u::<T>(x, s, norm_of(norm)?, out, var, scratch)?;
    Ok(())
});

export!(rm_spectralcore_irfft, rm_spectralcore_irfft_f32,
    (x: *const C, x_len: usize, norm: i32, out: *mut T, out_len: usize,
     scratch: *mut C, scratch_len: usize) {
    let (x, out) = (ro(x, x_len, "x")?, rw(out, out_len, "out")?);
    let scratch = rw(scratch, scratch_len, "scratch")?;
    irfft::<T>(x, norm_of(norm)?, out, scratch)?;
    Ok(())
});

export!(rm_spectralcore_irfft_u, rm_spectralcore_irfft_u_f32,
    (x: *const C, x_len: usize, std_dev: *const C, std_dev_len: usize, norm: i32,
     out: *mut T, out_len: usize, out_std_dev: *mut T, out_std_dev_len: usize,
     scratch: *mut C, scratch_len: usize) {
    let (x, s) = (ro(x, x_len, "x")?, ro(std_dev, std_dev_len, "std_dev")?);
    let (out, sd) = (rw(out, out_len, "out")?, rw(out_std_dev, out_std_dev_len, "out_std_dev")?);
    let scratch = rw(scratch, scratch_len, "scratch")?;
    irfft_u::<T>(x, s, norm_of(norm)?, out, sd, scratch)?;
    Ok(())
});

export!(rm_spectralcore_real_transform, rm_spectralcore_real_transform_f32,
    (x: *const T, x_len: usize, kind: i32, norm: i32, out: *mut T, out_len: usize,
     scratch: *mut C, scratch_len: usize) {
    let (x, out) = (ro(x, x_len, "x")?, rw(out, out_len, "out")?);
    let scratch = rw(scratch, scratch_len, "scratch")?;
    real_transform::<T>(x, kind_of(kind)?, norm_of(norm)?, out, scratch)?;
    Ok(())
});

export!(rm_spectralcore_inverse_real_transform, rm_spectralcore_inverse_real_transform_f32,
    (x: *const T, x_len: usize, kind: i32, norm: i32, out: *mut T, out_len: usize,
     scratch: *mut C, scratch_len: usize) {
    let (x, out) = (ro(x, x_len, "x")?, rw(out, out_len, "out")?);
    let scratch = rw(scratch, scratch_len, "scratch")?;
    inverse_real_transform::<T>(x, kind_of(kind)?, norm_of(norm)?, out, scratch)?;
    Ok(())
});

export!(rm_spectralcore_real_transform_u, rm_spectralcore_real_transform_u_f32,
    (x: *const T, x_len: usize, std_dev: *const T, std_dev_len: usize, kind: i32, norm: i32,
     out: *mut T, out_len: usize, out_std_dev: *mut T, out_std_dev_len: usize,
     scratch: *mut C, scratch_len: usize) {
    let (x, s) = (ro(x, x_len, "x")?, ro(std_dev, std_dev_len, "std_dev")?);
    let (out, sd) = (rw(out, out_len, "out")?, rw(out_std_dev, out_std_dev_len, "out_std_dev")?);
    let scratch = rw(scratch, scratch_len, "scratch")?;
    real_transform_u::<T>(x, s, kind_of(kind)?, norm_of(norm)?, out, sd, scratch)?;
    Ok(())
});

export!(rm_spectralcore_fftn, rm_spectralcore_fftn_f32,
    (x: *const C, x_len: usize, shape: *const usize, ndim: usize, axes: *const usize,
     axes_len: usize, direction: i32, norm: i32, out: *mut C, out_len: usize,
     scratch: *mut C, scratch_len: usize) {
    let (x, out) = (ro(x, x_len, "x")?, rw(out, out_len, "out")?);
    let (shape, axes) = (ro(shape, ndim, "shape")?, ro(axes, axes_len, "axes")?);
    let scratch = rw(scratch, scratch_len, "scratch")?;
    fftn::<T>(x, shape, axes, direction_of(direction)?, norm_of(norm)?, out, scratch)?;
    Ok(())
});

export!(rm_spectralcore_fftn_u, rm_spectralcore_fftn_u_f32,
    (x: *const C, x_len: usize, std_dev: *const C, std_dev_len: usize,
     shape: *const usize, ndim: usize, axes: *const usize, axes_len: usize,
     direction: i32, norm: i32, out: *mut C, out_len: usize, variance: *mut V,
     variance_len: usize, scratch: *mut C, scratch_len: usize) {
    let (x, s) = (ro(x, x_len, "x")?, ro(std_dev, std_dev_len, "std_dev")?);
    let (shape, axes) = (ro(shape, ndim, "shape")?, ro(axes, axes_len, "axes")?);
    let (out, var) = (rw(out, out_len, "out")?, rw(variance, variance_len, "variance")?);
    let scratch = rw(scratch, scratch_len, "scratch")?;
    let dn = (direction_of(direction)?, norm_of(norm)?);
    fftn_u::<T>(x, s, shape, axes, dn, out, var, scratch)?;
    Ok(())
});

export!(rm_spectralcore_rfftn, rm_spectralcore_rfftn_f32,
    (x: *const T, x_len: usize, shape: *const usize, ndim: usize, axes: *const usize,
     axes_len: usize, norm: i32, out: *mut C, out_len: usize,
     scratch: *mut C, scratch_len: usize) {
    let (x, out) = (ro(x, x_len, "x")?, rw(out, out_len, "out")?);
    let (shape, axes) = (ro(shape, ndim, "shape")?, ro(axes, axes_len, "axes")?);
    let scratch = rw(scratch, scratch_len, "scratch")?;
    rfftn::<T>(x, shape, axes, norm_of(norm)?, out, scratch)?;
    Ok(())
});

export!(rm_spectralcore_rfftn_u, rm_spectralcore_rfftn_u_f32,
    (x: *const T, x_len: usize, std_dev: *const T, std_dev_len: usize,
     shape: *const usize, ndim: usize, axes: *const usize, axes_len: usize,
     norm: i32, out: *mut C, out_len: usize, variance: *mut V, variance_len: usize,
     scratch: *mut C, scratch_len: usize) {
    let (x, s) = (ro(x, x_len, "x")?, ro(std_dev, std_dev_len, "std_dev")?);
    let (shape, axes) = (ro(shape, ndim, "shape")?, ro(axes, axes_len, "axes")?);
    let (out, var) = (rw(out, out_len, "out")?, rw(variance, variance_len, "variance")?);
    let scratch = rw(scratch, scratch_len, "scratch")?;
    rfftn_u::<T>(x, s, shape, axes, norm_of(norm)?, out, var, scratch)?;
    Ok(())
});

export!(rm_spectralcore_irfftn, rm_spectralcore_irfftn_f32,
    (x: *const C, x_len: usize, shape: *const usize, ndim: usize, axes: *const usize,
     axes_len: usize, norm: i32, out: *mut T, out_len: usize,
     scratch: *mut C, scratch_len: usize) {
    let (x, out) = (ro(x, x_len, "x")?, rw(out, out_len, "out")?);
    let (shape, axes) = (ro(shape, ndim, "shape")?, ro(axes, axes_len, "axes")?);
    let scratch = rw(scratch, scratch_len, "scratch")?;
    irfftn::<T>(x, shape, axes, norm_of(norm)?, out, scratch)?;
    Ok(())
});

export!(rm_spectralcore_irfftn_u, rm_spectralcore_irfftn_u_f32,
    (x: *const C, x_len: usize, std_dev: *const C, std_dev_len: usize,
     shape: *const usize, ndim: usize, axes: *const usize, axes_len: usize,
     norm: i32, out: *mut T, out_len: usize, out_std_dev: *mut T, out_std_dev_len: usize,
     scratch: *mut C, scratch_len: usize) {
    let (x, s) = (ro(x, x_len, "x")?, ro(std_dev, std_dev_len, "std_dev")?);
    let (shape, axes) = (ro(shape, ndim, "shape")?, ro(axes, axes_len, "axes")?);
    let (out, sd) = (rw(out, out_len, "out")?, rw(out_std_dev, out_std_dev_len, "out_std_dev")?);
    let scratch = rw(scratch, scratch_len, "scratch")?;
    irfftn_u::<T>(x, s, shape, axes, norm_of(norm)?, out, sd, scratch)?;
    Ok(())
});

export!(rm_spectralcore_hartley, rm_spectralcore_hartley_f32,
    (x: *const T, x_len: usize, norm: i32, out: *mut T, out_len: usize) {
    let (x, out) = (ro(x, x_len, "x")?, rw(out, out_len, "out")?);
    hartley::<T>(x, norm_of(norm)?, out)?;
    Ok(())
});

export!(rm_spectralcore_inverse_hartley, rm_spectralcore_inverse_hartley_f32,
    (x: *const T, x_len: usize, norm: i32, out: *mut T, out_len: usize) {
    let (x, out) = (ro(x, x_len, "x")?, rw(out, out_len, "out")?);
    inverse_hartley::<T>(x, norm_of(norm)?, out)?;
    Ok(())
});

export!(rm_spectralcore_hartley_u, rm_spectralcore_hartley_u_f32,
    (x: *const T, x_len: usize, std_dev: *const T, std_dev_len: usize, norm: i32,
     out: *mut T, out_len: usize, out_std_dev: *mut T, out_std_dev_len: usize) {
    let (x, s) = (ro(x, x_len, "x")?, ro(std_dev, std_dev_len, "std_dev")?);
    let (out, sd) = (rw(out, out_len, "out")?, rw(out_std_dev, out_std_dev_len, "out_std_dev")?);
    hartley_u::<T>(x, s, norm_of(norm)?, out, sd)?;
    Ok(())
});

export!(rm_spectralcore_mdct, rm_spectralcore_mdct_f32,
    (x: *const T, x_len: usize, window: *const T, window_len: usize, out: *mut T,
     out_len: usize) {
    let (x, w) = (ro(x, x_len, "x")?, ro(window, window_len, "window")?);
    mdct::<T>(x, w, rw(out, out_len, "out")?)?;
    Ok(())
});

export!(rm_spectralcore_imdct, rm_spectralcore_imdct_f32,
    (x: *const T, x_len: usize, window: *const T, window_len: usize, out: *mut T,
     out_len: usize) {
    let (x, w) = (ro(x, x_len, "x")?, ro(window, window_len, "window")?);
    imdct::<T>(x, w, rw(out, out_len, "out")?)?;
    Ok(())
});

export!(rm_spectralcore_walsh_hadamard, rm_spectralcore_walsh_hadamard_f32,
    (x: *const T, x_len: usize, order: i32, norm: i32, out: *mut T, out_len: usize) {
    let (x, out) = (ro(x, x_len, "x")?, rw(out, out_len, "out")?);
    walsh_hadamard::<T>(x, order_of(order)?, norm_of(norm)?, out)?;
    Ok(())
});

export!(rm_spectralcore_inverse_walsh_hadamard, rm_spectralcore_inverse_walsh_hadamard_f32,
    (x: *const T, x_len: usize, order: i32, norm: i32, out: *mut T, out_len: usize) {
    let (x, out) = (ro(x, x_len, "x")?, rw(out, out_len, "out")?);
    inverse_walsh_hadamard::<T>(x, order_of(order)?, norm_of(norm)?, out)?;
    Ok(())
});

export!(rm_spectralcore_fftfreq, rm_spectralcore_fftfreq_f32,
    (spacing: T, out: *mut T, out_len: usize) {
    fftfreq::<T>(spacing, rw(out, out_len, "out")?)?;
    Ok(())
});

export!(rm_spectralcore_rfftfreq, rm_spectralcore_rfftfreq_f32,
    (n: usize, spacing: T, out: *mut T, out_len: usize) {
    rfftfreq::<T>(n, spacing, rw(out, out_len, "out")?)?;
    Ok(())
});

export!(rm_spectralcore_fftshift, rm_spectralcore_fftshift_f32,
    (x: *mut C, x_len: usize, shape: *const usize, ndim: usize, axes: *const usize,
     axes_len: usize) {
    let x = rw(x, x_len, "x")?;
    fftshift::<C>(x, ro(shape, ndim, "shape")?, ro(axes, axes_len, "axes")?)?;
    Ok(())
});

export!(rm_spectralcore_ifftshift, rm_spectralcore_ifftshift_f32,
    (x: *mut C, x_len: usize, shape: *const usize, ndim: usize, axes: *const usize,
     axes_len: usize) {
    let x = rw(x, x_len, "x")?;
    ifftshift::<C>(x, ro(shape, ndim, "shape")?, ro(axes, axes_len, "axes")?)?;
    Ok(())
});

export!(rm_spectralcore_transform_axes, rm_spectralcore_transform_axes_f32,
    (x: *const C, x_len: usize, shape: *const usize, ndim: usize, kinds: *const i32,
     kinds_len: usize, norm: i32, out: *mut C, out_len: usize,
     scratch: *mut C, scratch_len: usize) {
    let (x, out) = (ro(x, x_len, "x")?, rw(out, out_len, "out")?);
    let shape = ro(shape, ndim, "shape")?;
    let (kinds, count) = axes_of(kinds, kinds_len)?;
    let scratch = rw(scratch, scratch_len, "scratch")?;
    transform_axes::<T>(x, shape, kinds.get(..count).unwrap_or(&[]), norm_of(norm)?, out, scratch)?;
    Ok(())
});

export!(rm_spectralcore_transform_axes_u, rm_spectralcore_transform_axes_u_f32,
    (x: *const C, x_len: usize, std_dev: *const C, std_dev_len: usize, shape: *const usize,
     ndim: usize, kinds: *const i32, kinds_len: usize, norm: i32, out: *mut C, out_len: usize,
     variance: *mut V, variance_len: usize, scratch: *mut C, scratch_len: usize) {
    let (x, s) = (ro(x, x_len, "x")?, ro(std_dev, std_dev_len, "std_dev")?);
    let (out, var) = (rw(out, out_len, "out")?, rw(variance, variance_len, "variance")?);
    let shape = ro(shape, ndim, "shape")?;
    let (kinds, count) = axes_of(kinds, kinds_len)?;
    let scratch = rw(scratch, scratch_len, "scratch")?;
    let kinds = kinds.get(..count).unwrap_or(&[]);
    transform_axes_u::<T>(x, s, shape, kinds, norm_of(norm)?, out, var, scratch)?;
    Ok(())
});

export!(rm_spectralcore_fft_batch, rm_spectralcore_fft_batch_f32,
    (x: *const C, x_len: usize, offsets: *const usize, offsets_len: usize, direction: i32,
     norm: i32, out: *mut C, out_len: usize, scratch: *mut C, scratch_len: usize) {
    let (x, out) = (ro(x, x_len, "x")?, rw(out, out_len, "out")?);
    let offsets = ro(offsets, offsets_len, "offsets")?;
    let scratch = rw(scratch, scratch_len, "scratch")?;
    fft_batch::<T>(x, offsets, direction_of(direction)?, norm_of(norm)?, out, scratch)?;
    Ok(())
});

export!(rm_spectralcore_fft_batch_u, rm_spectralcore_fft_batch_u_f32,
    (x: *const C, x_len: usize, std_dev: *const C, std_dev_len: usize, offsets: *const usize,
     offsets_len: usize, direction: i32, norm: i32, out: *mut C, out_len: usize,
     variance: *mut V, variance_len: usize, scratch: *mut C, scratch_len: usize) {
    let (x, s) = (ro(x, x_len, "x")?, ro(std_dev, std_dev_len, "std_dev")?);
    let (out, var) = (rw(out, out_len, "out")?, rw(variance, variance_len, "variance")?);
    let offsets = ro(offsets, offsets_len, "offsets")?;
    let scratch = rw(scratch, scratch_len, "scratch")?;
    let dn = (direction_of(direction)?, norm_of(norm)?);
    fft_batch_u::<T>(x, s, offsets, dn.0, dn.1, out, var, scratch)?;
    Ok(())
});

export!(rm_spectralcore_polar, rm_spectralcore_polar_f32,
    (value: C, variance: V, out: *mut Polar<T>) {
    if out.is_null() {
        return Err(Fail::Null("out"));
    }
    let p = polar::<T>(value, variance)?;
    store_polar(out, p);
    Ok(())
});

fn store_polar<T>(out: *mut Polar<T>, value: Polar<T>) {
    if out.is_aligned() {
        // SAFETY: the export that calls this has the contract that a non-null `out` points to
        // one writable `Polar`; null is checked by the caller and alignment above.
        unsafe { *out = value };
    }
}

/// The length of the scratch slice of `rm_spectralcore_fft`, in complex numbers.
#[unsafe(no_mangle)]
pub extern "C" fn rm_spectralcore_fft_scratch_len(n: usize) -> usize {
    fft_scratch_len(n)
}

/// The length of the scratch slice of the real transforms, in complex numbers; 0 for a `kind`
/// that is not from 0 to 15.
#[unsafe(no_mangle)]
pub extern "C" fn rm_spectralcore_real_scratch_len(n: usize, kind: i32) -> usize {
    kind_of(kind).map_or(0, |k| real_scratch_len(n, k))
}

/// The length of the scratch slice of `rm_spectralcore_fftn`; 0 when a pointer is null.
///
/// # Safety
/// Each pointer is null only when its length is 0, or points to as many items as its length says.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralcore_fftn_scratch_len(
    shape: *const usize,
    ndim: usize,
    axes: *const usize,
    axes_len: usize,
) -> usize {
    match (ro(shape, ndim, "shape"), ro(axes, axes_len, "axes")) {
        (Ok(s), Ok(a)) => fftn_scratch_len(s, a),
        _ => 0,
    }
}

/// The length of the scratch slice of `rm_spectralcore_rfftn`; 0 when a pointer is null.
///
/// # Safety
/// Each pointer is null only when its length is 0, or points to as many items as its length says.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralcore_rfftn_scratch_len(
    shape: *const usize,
    ndim: usize,
    axes: *const usize,
    axes_len: usize,
) -> usize {
    match (ro(shape, ndim, "shape"), ro(axes, axes_len, "axes")) {
        (Ok(s), Ok(a)) => rfftn_scratch_len(s, a),
        _ => 0,
    }
}

/// The length of the scratch slice of `rm_spectralcore_irfftn`; 0 when a pointer is null.
///
/// # Safety
/// Each pointer is null only when its length is 0, or points to as many items as its length says.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralcore_irfftn_scratch_len(
    shape: *const usize,
    ndim: usize,
    axes: *const usize,
    axes_len: usize,
) -> usize {
    match (ro(shape, ndim, "shape"), ro(axes, axes_len, "axes")) {
        (Ok(s), Ok(a)) => irfftn_scratch_len(s, a),
        _ => 0,
    }
}

/// The length of the scratch slice of `rm_spectralcore_transform_axes`; 0 for a bad argument.
///
/// # Safety
/// Each pointer is null only when its length is 0, or points to as many items as its length says.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralcore_transform_axes_scratch_len(
    shape: *const usize,
    ndim: usize,
    kinds: *const i32,
    kinds_len: usize,
) -> usize {
    match (ro(shape, ndim, "shape"), axes_of(kinds, kinds_len)) {
        (Ok(s), Ok((k, count))) => transform_axes_scratch_len(s, k.get(..count).unwrap_or(&[])),
        _ => 0,
    }
}

/// The length of the scratch slice of `rm_spectralcore_fft_batch`; 0 when a pointer is null.
///
/// # Safety
/// `offsets` is null only when `offsets_len` is 0, or points to `offsets_len` items.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralcore_fft_batch_scratch_len(
    offsets: *const usize,
    offsets_len: usize,
) -> usize {
    ro(offsets, offsets_len, "offsets").map_or(0, fft_batch_scratch_len)
}

/// The next product of 2, 3 and 5 that is not below `n`, written to `*out`.
///
/// # Safety
/// `out` points to one `size_t`; `detail` is null or points to one `Detail`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_spectralcore_next_fast_len(
    n: usize,
    out: *mut usize,
    detail: *mut Detail,
) -> i32 {
    finish(detail, || {
        if out.is_null() {
            return Err(Fail::Null("out"));
        }
        let v = next_fast_len(n)?;
        let slot = rw(out, 1, "out")?;
        for s in slot {
            *s = v;
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::{Detail, STATUS_INTERNAL, finish};

    #[test]
    fn an_induced_panic_becomes_internal_status_and_detail() {
        let mut detail = Detail {
            kind: -1,
            argument: [255; 32],
            reason: [255; 64],
        };
        let status = finish(&raw mut detail, || panic!("controlled boundary test"));
        assert_eq!(status, STATUS_INTERNAL);
        assert_eq!(detail.kind, STATUS_INTERNAL);
        assert_eq!(detail.argument, [0; 32]);
        assert!(detail.reason.starts_with(b"internal error\0"));
        assert_eq!(
            finish(core::ptr::null_mut(), || panic!("no detail")),
            STATUS_INTERNAL
        );
    }
}
