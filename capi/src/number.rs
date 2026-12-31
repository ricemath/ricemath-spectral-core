//! Conversion of exact C inputs in caller-owned buffers.

use ricemath_spectral_core::{Error, ExactNumber};

use super::Fail;

/// The C `rm_ratio` input. The denominator must not be zero.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Ratio {
    /// The numerator.
    pub num: i64,
    /// The denominator.
    pub den: i64,
}

pub(super) fn ratio_real(value: Ratio) -> Option<f64> {
    let fraction = (value.num, value.den).to_fraction()?;
    if fraction.is_integer() {
        // Check the reduced integer too: a ratio must not hide a lossy integer input.
        u64::try_from(fraction.numer().unsigned_abs())
            .ok()?
            .to_f64()?;
    }
    fraction.to_f64()
}

pub(super) fn fill_numbers<'a, T>(
    input: &[T],
    work: &'a mut [f64],
    convert: impl Fn(&T) -> Option<f64>,
) -> Result<&'a [f64], Fail> {
    let found = work.len();
    let work = work.get_mut(..input.len()).ok_or(Error::Length {
        name: "work",
        expected: input.len(),
        found,
    })?;
    for (out, value) in work.iter_mut().zip(input) {
        *out = convert(value).ok_or(Error::InvalidInput {
            name: "x",
            reason: "must be a valid ratio or an integer that f64 holds",
        })?;
    }
    Ok(work)
}
