//! The WebAssembly build of `ricemath-spectral-core`. It has no `wasm-bindgen`: the module exports
//! plain functions with numbers, and `wasm/js/index.js` calls them. The transform exports are
//! those of the C library (`rm_spectralcore_<name>`, f64 and `_f32`). This crate adds `rmw_alloc`,
//! `rmw_free` and `rmw_polar`.
//!
//! This crate uses `unsafe` only at the memory boundary: `rmw_alloc`, `rmw_free` and `rmw_polar`.

pub use ricemath_spectral_core_capi::*;

use ricemath_spectral_core::{Complex, ComplexVariance, Polar};

/// Gives `n` bytes of memory to the caller, aligned to 8 bytes. It returns 0 when `n` is 0 or the
/// memory is not available. The caller gives it back with `rmw_free` and the same `n`.
#[unsafe(no_mangle)]
pub extern "C" fn rmw_alloc(n: usize) -> usize {
    if n == 0 {
        return 0;
    }
    let words = n.div_ceil(8);
    let mut v: Vec<u64> = Vec::new();
    if v.try_reserve_exact(words).is_err() {
        return 0;
    }
    v.resize(words, 0);
    let p = Box::leak(v.into_boxed_slice()).as_mut_ptr();
    p as usize
}

/// Gives back memory from `rmw_alloc`.
///
/// # Safety
/// `p` and `n` are the pointer and the size of one earlier call of `rmw_alloc`, not yet freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmw_free(p: usize, n: usize) {
    if p == 0 || n == 0 {
        return;
    }
    let words = n.div_ceil(8);
    let slice = core::ptr::slice_from_raw_parts_mut(p as *mut u64, words);
    // SAFETY: by the contract, `p` came from `rmw_alloc(n)`, which leaked a boxed slice of exactly
    // `words` items.
    drop(unsafe { Box::from_raw(slice) });
}

/// Amplitude and phase of a complex number with the uncertainty of each. `out` points to four
/// f64 (amplitude, its standard uncertainty, phase, its standard uncertainty). `detail` is as in
/// the C library. The return value is the status.
///
/// # Safety
/// `out` points to 4 writable f64 and `detail` is null or points to one `Detail`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmw_polar(
    re: f64,
    im: f64,
    var_re: f64,
    var_im: f64,
    covariance: f64,
    out: *mut Polar<f64>,
    detail: *mut Detail,
) -> i32 {
    let v = ComplexVariance {
        re: var_re,
        im: var_im,
        covariance,
    };
    // SAFETY: the contract of this function is the contract of the C export.
    unsafe { rm_spectralcore_polar(Complex { re, im }, v, out, detail) }
}
