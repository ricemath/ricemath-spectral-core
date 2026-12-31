//! Discrete Fourier, cosine and sine transforms for f32 and f64 with numpy conventions: any length, any choice of axes, a different transform on each axis, batches of unequal length and exact output uncertainties. `no_std`, no allocation, bit-identical on every platform through libm.
//!
//! A Fourier transform turns a list of samples into the frequencies that the list contains. The cosine and sine transforms do the same for real data with fixed ends. Each function that takes measured samples has a `_u` form that also gives the exact uncertainty of each result.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! # How it fits
//!
//! - Fourier transforms of any length: [`fft`], [`rfft`], [`irfft`] and [`next_fast_len`]. The plain definition is [`dft_direct`].
//! - Cosine and sine transforms of types I to IV: [`real_transform`] and [`inverse_real_transform`], with [`RealKind`].
//! - Arrays with several axes: [`fftn`], [`rfftn`], [`irfftn`], [`transform_axes`] and [`fft_batch`]. Frequency lists and shifts: [`fftfreq`], [`rfftfreq`], [`fftshift`] and [`ifftshift`].
//! - Uncertainties: the `_u` forms, such as [`fft_u`], and [`polar`] for amplitude and phase.
//! - Each buffer comes from the caller. The functions `fft_scratch_len`, `real_scratch_len` and the other `_scratch_len` functions give the size of the `scratch` slice.
//!
//! # Without the standard library
//!
//! The default build has the feature `std`. This library has no feature that you must select. The feature `std` is on by default, and the library has no code that needs it today, so it gives no function. For a system without the standard library, such as a small chip, turn the default off in `Cargo.toml`:
//!
//! ```toml
//! [dependencies]
//! ricemath-spectral-core = { version = "0.1.0", default-features = false }
//! ```
//!
//! The library has no other features that you can select.
#![no_std]
#![forbid(unsafe_code)]

mod axes;
mod complex;
mod cosine;
mod dft;
mod error;
mod float;
mod fourier;
mod kernel;
mod mixed;
mod number;
mod realn;
mod trig;
mod uncertainty;

pub use axes::{
    fftfreq, fftfreq_ratio, fftn, fftn_scratch_len, fftn_u, fftshift, ifftshift, rfftfreq,
    rfftfreq_ratio,
};
pub use complex::Complex;
pub use cosine::{
    RealKind, inverse_real_transform, inverse_real_transform_ratio, real_scratch_len,
    real_transform, real_transform_ratio, real_transform_u,
};
pub use dft::{Direction, Norm, dft_direct, dft_direct_u};
pub use error::Error;
pub use float::Float;
pub use fourier::{
    fft, fft_scratch_len, fft_u, irfft, irfft_u, next_fast_len, rfft, rfft_ratio, rfft_u,
};
pub use mixed::{
    AxisKind, fft_batch, fft_batch_scratch_len, fft_batch_u, transform_axes,
    transform_axes_scratch_len, transform_axes_u,
};
pub use number::{ExactNumber, Fraction};
pub use realn::{
    irfftn, irfftn_scratch_len, irfftn_u, rfftn, rfftn_ratio, rfftn_scratch_len, rfftn_u,
};
pub use trig::{
    WalshOrder, hartley, hartley_ratio, hartley_u, imdct, imdct_ratio, inverse_hartley,
    inverse_hartley_ratio, inverse_walsh_hadamard, inverse_walsh_hadamard_ratio, mdct, mdct_ratio,
    walsh_hadamard, walsh_hadamard_ratio,
};
pub use uncertainty::{ComplexVariance, Polar, polar};
