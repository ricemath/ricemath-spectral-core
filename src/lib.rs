//! Discrete Fourier, cosine and sine transforms for f32 and f64 with numpy conventions: any length, any choice of axes, a different transform on each axis, batches of unequal length and exact output uncertainties. `no_std`, no allocation, bit-identical on every platform through libm.
//!
//! The seed has `dft_direct`, `dft_direct_u`, `polar`, types `Complex`, `ComplexVariance`, `Direction` and `Norm`. `PLAN.md` lists the functions that follow.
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
mod uncertainty;

pub use axes::{fftfreq, fftn, fftn_scratch_len, fftn_u, fftshift, ifftshift, rfftfreq};
pub use complex::Complex;
pub use cosine::{
    RealKind, inverse_real_transform, real_scratch_len, real_transform, real_transform_u,
};
pub use dft::{Direction, Norm, dft_direct, dft_direct_u};
pub use error::Error;
pub use float::Float;
pub use fourier::{fft, fft_scratch_len, fft_u, irfft, irfft_u, next_fast_len, rfft, rfft_u};
pub use mixed::{
    AxisKind, fft_batch, fft_batch_scratch_len, fft_batch_u, transform_axes,
    transform_axes_scratch_len, transform_axes_u,
};
pub use uncertainty::{ComplexVariance, Polar, polar};
