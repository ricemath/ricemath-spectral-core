//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_spectral_core::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// The same as `run` for a function that moves data and does not compute with it: NaN is a permitted input, and
/// the moved NaN is a permitted result (the documentation of `fftshift` and `ifftshift` says that they only reorder).
fn run_nan<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    assert!(result.is_ok(), "panic in {name}{a:?}");
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep_with<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    run: impl Fn(&str, &[f64], &dyn Fn() -> Result<R, E>),
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, &|| call(a));
                }
            }
        }
    }
}

fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    sweep_with(name, good, |n, a, c| run(n, a, c), call);
}

fn sweep_nan<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    sweep_with(name, good, |n, a, c| run_nan(n, a, c), call);
}

type Z = Complex<f64>;
const F: Direction = Direction::Forward;
const B: Norm = Norm::Backward;
const KINDS: [RealKind; 4] = [
    RealKind::Dct1,
    RealKind::Dct2,
    RealKind::Dct3,
    RealKind::Dct4,
];

/// A list index or a size as a number for a message; a huge size gives the largest `u32`.
fn f(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// `n` complex numbers: the pairs of `v` first, then fixed numbers.
fn zl(v: &[f64], n: usize) -> Vec<Z> {
    (0..n)
        .map(|k| Z {
            re: v.get(2 * k).copied().unwrap_or(0.5 + f(k)),
            im: v.get(2 * k + 1).copied().unwrap_or(0.25),
        })
        .collect()
}

/// `n` real numbers: `v` first, then fixed numbers.
fn rl(v: &[f64], n: usize) -> Vec<f64> {
    (0..n)
        .map(|k| v.get(k).copied().unwrap_or(0.5 + f(k)))
        .collect()
}

fn zero() -> Z {
    Z { re: 0.0, im: 0.0 }
}

fn var0() -> ComplexVariance<f64> {
    ComplexVariance {
        re: 0.0,
        im: 0.0,
        covariance: 0.0,
    }
}

fn z(n: usize) -> Vec<Z> {
    vec![zero(); n]
}

fn v(n: usize) -> Vec<ComplexVariance<f64>> {
    vec![var0(); n]
}

fn scratch(n: usize) -> Vec<Z> {
    z(n + fft_scratch_len(n) + 64)
}

#[test]
fn fourier_life() {
    sweep("fft", [1.5, 2.5, 0.5], |[a, b, c]| {
        let mut out = z(2);
        fft(&zl(&[a, b, c], 2), F, B, &mut out, &mut scratch(2)).map(|()| out)
    });
    sweep("fft_u", [1.5, 2.5, 0.1, 0.2], |[a, b, s, t]| {
        let (mut out, mut var) = (z(2), v(2));
        fft_u(
            &zl(&[a, b], 2),
            &zl(&[s, t], 2),
            F,
            B,
            &mut out,
            &mut var,
            &mut scratch(2),
        )
        .map(|()| (out, var))
    });
    sweep("dft_direct", [1.5, 2.5, 0.5], |[a, b, c]| {
        let mut out = z(2);
        dft_direct(&zl(&[a, b, c], 2), F, B, &mut out).map(|()| out)
    });
    sweep("dft_direct_u", [1.5, 2.5, 0.1, 0.2], |[a, b, s, t]| {
        let (mut out, mut var) = (z(2), v(2));
        dft_direct_u(&zl(&[a, b], 2), &zl(&[s, t], 2), F, B, &mut out, &mut var)
            .map(|()| (out, var))
    });
}

#[test]
fn fourier_life_two() {
    sweep("rfft", [1.5, 2.5, 0.5], |[a, b, c]| {
        let mut out = z(2);
        rfft(&rl(&[a, b, c], 3), B, &mut out, &mut scratch(3)).map(|()| out)
    });
    sweep("rfft_u", [1.5, 2.5, 0.1, 0.2], |[a, b, s, t]| {
        let (mut out, mut var) = (z(2), v(2));
        rfft_u(
            &rl(&[a, b], 3),
            &rl(&[s, t], 3),
            B,
            &mut out,
            &mut var,
            &mut scratch(3),
        )
        .map(|()| (out, var))
    });
    sweep("irfft", [1.5, 2.5, 0.5], |[a, b, c]| {
        let mut out = vec![0.0; 2];
        irfft(&zl(&[a, b, c], 2), B, &mut out, &mut scratch(2)).map(|()| out)
    });
    sweep("irfft_u", [1.5, 2.5, 0.1, 0.2], |[a, b, s, t]| {
        let (mut out, mut sd) = (vec![0.0; 2], vec![0.0; 2]);
        irfft_u(
            &zl(&[a, b], 2),
            &zl(&[s, t], 2),
            B,
            &mut out,
            &mut sd,
            &mut scratch(2),
        )
        .map(|()| (out, sd))
    });
    sweep("fft_batch", [1.5, 2.5, 0.5], |[a, b, c]| {
        let mut out = z(3);
        fft_batch(
            &zl(&[a, b, c], 3),
            &[0, 1, 3],
            F,
            B,
            &mut out,
            &mut scratch(3),
        )
        .map(|()| out)
    });
    sweep("fft_batch_u", [1.5, 2.5, 0.1, 0.2], |[a, b, s, t]| {
        let (mut out, mut var) = (z(3), v(3));
        fft_batch_u(
            &zl(&[a, b], 3),
            &zl(&[s, t], 3),
            &[0, 1, 3],
            F,
            B,
            &mut out,
            &mut var,
            &mut scratch(3),
        )
        .map(|()| (out, var))
    });
}

#[test]
fn real_transform_life() {
    for kind in KINDS {
        sweep("real_transform", [1.5, 2.5, 0.5], |[a, b, c]| {
            let mut out = vec![0.0; 3];
            real_transform(&rl(&[a, b, c], 3), kind, B, &mut out, &mut scratch(3)).map(|()| out)
        });
        sweep("inverse_real_transform", [1.5, 2.5, 0.5], |[a, b, c]| {
            let mut out = vec![0.0; 3];
            inverse_real_transform(&rl(&[a, b, c], 3), kind, B, &mut out, &mut scratch(3))
                .map(|()| out)
        });
        sweep("real_transform_u", [1.5, 2.5, 0.1, 0.2], |[a, b, s, t]| {
            let (mut out, mut sd) = (vec![0.0; 3], vec![0.0; 3]);
            real_transform_u(
                &rl(&[a, b], 3),
                &rl(&[s, t], 3),
                kind,
                B,
                &mut out,
                &mut sd,
                &mut scratch(3),
            )
            .map(|()| (out, sd))
        });
    }
}

#[test]
fn several_axes_life() {
    sweep("fftn", [1.5, 2.5, 0.5], |[a, b, c]| {
        let mut out = z(4);
        fftn(
            &zl(&[a, b, c], 4),
            &[2, 2],
            &[0, 1],
            F,
            B,
            &mut out,
            &mut scratch(8),
        )
        .map(|()| out)
    });
    sweep("fftn_u", [1.5, 2.5, 0.1, 0.2], |[a, b, s, t]| {
        let (mut out, mut var) = (z(4), v(4));
        fftn_u(
            &zl(&[a, b], 4),
            &zl(&[s, t], 4),
            &[2, 2],
            &[0, 1],
            (F, B),
            &mut out,
            &mut var,
            &mut scratch(8),
        )
        .map(|()| (out, var))
    });
    sweep("rfftn", [1.5, 2.5, 0.5], |[a, b, c]| {
        let mut out = z(4);
        rfftn(
            &rl(&[a, b, c], 4),
            &[2, 2],
            &[0, 1],
            B,
            &mut out,
            &mut scratch(8),
        )
        .map(|()| out)
    });
    sweep("rfftn_u", [1.5, 2.5, 0.1, 0.2], |[a, b, s, t]| {
        let (mut out, mut var) = (z(4), v(4));
        rfftn_u(
            &rl(&[a, b], 4),
            &rl(&[s, t], 4),
            &[2, 2],
            &[0, 1],
            B,
            &mut out,
            &mut var,
            &mut scratch(8),
        )
        .map(|()| (out, var))
    });
}

#[test]
fn several_axes_life_two() {
    sweep("irfftn", [1.5, 2.5, 0.5], |[a, b, c]| {
        let mut out = vec![0.0; 4];
        irfftn(
            &zl(&[a, b, c], 4),
            &[2, 2],
            &[0, 1],
            B,
            &mut out,
            &mut scratch(8),
        )
        .map(|()| out)
    });
    sweep("irfftn_u", [1.5, 2.5, 0.1, 0.2], |[a, b, s, t]| {
        let (mut out, mut sd) = (vec![0.0; 4], vec![0.0; 4]);
        irfftn_u(
            &zl(&[a, b], 4),
            &zl(&[s, t], 4),
            &[2, 2],
            &[0, 1],
            B,
            &mut out,
            &mut sd,
            &mut scratch(8),
        )
        .map(|()| (out, sd))
    });
}

#[test]
fn several_axes_life_three() {
    let kinds = [AxisKind::Fourier(F), AxisKind::Real(RealKind::Dct2)];
    sweep("transform_axes", [1.5, 2.5, 0.5], |[a, b, c]| {
        let mut out = z(4);
        transform_axes(
            &zl(&[a, b, c], 4),
            &[2, 2],
            &kinds,
            B,
            &mut out,
            &mut scratch(8),
        )
        .map(|()| out)
    });
    sweep("transform_axes_u", [1.5, 2.5, 0.1, 0.2], |[a, b, s, t]| {
        let (mut out, mut var) = (z(4), v(4));
        transform_axes_u(
            &zl(&[a, b], 4),
            &zl(&[s, t], 4),
            &[2, 2],
            &kinds,
            B,
            &mut out,
            &mut var,
            &mut scratch(8),
        )
        .map(|()| (out, var))
    });
}

#[test]
fn frequency_and_shift_life() {
    sweep("fftfreq", [0.5], |[s]| {
        let mut out = vec![0.0; 4];
        fftfreq(s, &mut out).map(|()| out)
    });
    sweep("rfftfreq", [0.5], |[s]| {
        let mut out = vec![0.0; 3];
        rfftfreq(4, s, &mut out).map(|()| out)
    });
    // NaN is a permitted input of `fftshift` and `ifftshift`: they only reorder the items.
    sweep_nan("fftshift", [1.5, 2.5, 0.5], |[a, b, c]| {
        let mut x = rl(&[a, b, c], 6);
        fftshift(&mut x, &[2, 3], &[0, 1]).map(|()| x.len())
    });
    sweep_nan("ifftshift", [1.5, 2.5, 0.5], |[a, b, c]| {
        let mut x = rl(&[a, b, c], 6);
        ifftshift(&mut x, &[2, 3], &[0, 1]).map(|()| x.len())
    });
}

#[test]
fn real_signal_life() {
    sweep("hartley", [1.5, 2.5, 0.5], |[a, b, c]| {
        let mut out = vec![0.0; 3];
        hartley(&rl(&[a, b, c], 3), B, &mut out).map(|()| out)
    });
    sweep("inverse_hartley", [1.5, 2.5, 0.5], |[a, b, c]| {
        let mut out = vec![0.0; 3];
        inverse_hartley(&rl(&[a, b, c], 3), B, &mut out).map(|()| out)
    });
    sweep("hartley_u", [1.5, 2.5, 0.1, 0.2], |[a, b, s, t]| {
        let (mut out, mut sd) = (vec![0.0; 3], vec![0.0; 3]);
        hartley_u(&rl(&[a, b], 3), &rl(&[s, t], 3), B, &mut out, &mut sd).map(|()| (out, sd))
    });
    sweep("mdct", [1.5, 2.5, 0.5, 0.7], |[a, b, c, d]| {
        let mut out = vec![0.0; 2];
        mdct(&rl(&[a, b], 4), &rl(&[c, d], 4), &mut out).map(|()| out)
    });
    sweep("imdct", [1.5, 2.5, 0.5, 0.7], |[a, b, c, d]| {
        let mut out = vec![0.0; 4];
        imdct(&rl(&[a, b], 2), &rl(&[c, d], 4), &mut out).map(|()| out)
    });
    for order in [WalshOrder::Natural, WalshOrder::Sequency] {
        sweep("walsh_hadamard", [1.5, 2.5, 0.5], |[a, b, c]| {
            let mut out = vec![0.0; 4];
            walsh_hadamard(&rl(&[a, b, c], 4), order, B, &mut out).map(|()| out)
        });
        sweep("inverse_walsh_hadamard", [1.5, 2.5, 0.5], |[a, b, c]| {
            let mut out = vec![0.0; 4];
            inverse_walsh_hadamard(&rl(&[a, b, c], 4), order, B, &mut out).map(|()| out)
        });
    }
    sweep(
        "polar",
        [1.5, 2.5, 0.1, 0.2, 0.01],
        |[re, im, vr, vi, cov]| {
            polar(
                Z { re, im },
                ComplexVariance {
                    re: vr,
                    im: vi,
                    covariance: cov,
                },
            )
        },
    );
}

const WHOLE: [usize; 5] = [0, 1, 2, usize::MAX - 1, usize::MAX];

/// The whole number arguments: 0, 1 and the largest values of `usize` (it has no -1).
#[test]
fn whole_number_life() {
    for n in WHOLE {
        let a = [f(n)];
        run("next_fast_len", &a, || next_fast_len(n));
        run("fft_scratch_len", &a, || Ok::<_, Error>(fft_scratch_len(n)));
        for kind in KINDS {
            run("real_scratch_len", &a, || {
                Ok::<_, Error>(real_scratch_len(n, kind))
            });
        }
        run("rfftfreq", &a, || rfftfreq(n.min(8), 0.5, &mut [0.0; 3]));
        run("rfftfreq", &a, || rfftfreq(n, 0.5, &mut [0.0; 3]));
        for m in WHOLE {
            let a = [f(n), f(m)];
            let kinds = [AxisKind::Fourier(F), AxisKind::Real(RealKind::Dct2)];
            run("fftn_scratch_len", &a, || {
                Ok::<_, Error>(fftn_scratch_len(&[n, m], &[0, 1]))
            });
            run("rfftn_scratch_len", &a, || {
                Ok::<_, Error>(rfftn_scratch_len(&[n, m], &[0, 1]))
            });
            run("irfftn_scratch_len", &a, || {
                Ok::<_, Error>(irfftn_scratch_len(&[n, m], &[0, 1]))
            });
            run("transform_axes_scratch_len", &a, || {
                Ok::<_, Error>(transform_axes_scratch_len(&[n, m], &kinds))
            });
            run("fft_batch_scratch_len", &a, || {
                Ok::<_, Error>(fft_batch_scratch_len(&[n, m]))
            });
            run("fftn", &a, || {
                fftn(
                    &zl(&[], 4),
                    &[n, m],
                    &[0, 1],
                    F,
                    B,
                    &mut z(4),
                    &mut scratch(8),
                )
            });
            run("rfftn", &a, || {
                rfftn(&rl(&[], 4), &[n, m], &[0, 1], B, &mut z(4), &mut scratch(8))
            });
            run("irfftn", &a, || {
                irfftn(
                    &zl(&[], 4),
                    &[n, m],
                    &[0, 1],
                    B,
                    &mut [0.0; 4],
                    &mut scratch(8),
                )
            });
            run("transform_axes", &a, || {
                transform_axes(&zl(&[], 4), &[n, m], &kinds, B, &mut z(4), &mut scratch(8))
            });
            run("fft_batch", &a, || {
                fft_batch(&zl(&[], 4), &[n, m], F, B, &mut z(4), &mut scratch(8))
            });
            run("fftshift", &a, || fftshift(&mut [0.0; 4], &[n, m], &[0, 1]));
            run("ifftshift", &a, || {
                ifftshift(&mut [0.0; 4], &[n, m], &[0, 1])
            });
            run("fftn_axes", &a, || {
                fftn(
                    &zl(&[], 4),
                    &[2, 2],
                    &[n, m],
                    F,
                    B,
                    &mut z(4),
                    &mut scratch(8),
                )
            });
        }
    }
}

/// Empty lists and lists of a wrong length: an error, never a panic.
#[test]
fn empty_and_wrong_length_lists() {
    for n in [0, 1, 2, 3, 5] {
        for m in [0, 1, 3, 4, 7] {
            let a = [f(n), f(m)];
            run("fft", &a, || fft(&zl(&[], n), F, B, &mut z(m), &mut z(m)));
            run("fft_u", &a, || {
                fft_u(
                    &zl(&[], n),
                    &zl(&[], m),
                    F,
                    B,
                    &mut z(n),
                    &mut v(m),
                    &mut z(m),
                )
            });
            run("dft_direct", &a, || {
                dft_direct(&zl(&[], n), F, B, &mut z(m))
            });
            run("dft_direct_u", &a, || {
                dft_direct_u(&zl(&[], n), &zl(&[], m), F, B, &mut z(n), &mut v(m))
            });
            run("rfft", &a, || rfft(&rl(&[], n), B, &mut z(m), &mut z(m)));
            run("rfft_u", &a, || {
                rfft_u(&rl(&[], n), &rl(&[], m), B, &mut z(n), &mut v(m), &mut z(m))
            });
            run("irfft", &a, || {
                irfft(&zl(&[], n), B, &mut vec![0.0; m], &mut z(m))
            });
            run("irfft_u", &a, || {
                irfft_u(
                    &zl(&[], n),
                    &zl(&[], m),
                    B,
                    &mut vec![0.0; n],
                    &mut vec![0.0; m],
                    &mut z(m),
                )
            });
            for kind in KINDS {
                run("real_transform", &a, || {
                    real_transform(&rl(&[], n), kind, B, &mut vec![0.0; m], &mut z(m))
                });
                run("inverse_real_transform", &a, || {
                    inverse_real_transform(&rl(&[], n), kind, B, &mut vec![0.0; m], &mut z(m))
                });
                run("real_transform_u", &a, || {
                    real_transform_u(
                        &rl(&[], n),
                        &rl(&[], m),
                        kind,
                        B,
                        &mut vec![0.0; n],
                        &mut vec![0.0; m],
                        &mut z(m),
                    )
                });
            }
        }
    }
}

#[test]
fn empty_and_wrong_length_lists_two() {
    for n in [0, 1, 2, 3, 5] {
        for m in [0, 1, 3, 4, 7] {
            let a = [f(n), f(m)];
            run("fftn_u", &a, || {
                fftn_u(
                    &zl(&[], n),
                    &zl(&[], m),
                    &[2, 2],
                    &[0, 1],
                    (F, B),
                    &mut z(n),
                    &mut v(m),
                    &mut z(m),
                )
            });
            run("rfftn_u", &a, || {
                rfftn_u(
                    &rl(&[], n),
                    &rl(&[], m),
                    &[2, 2],
                    &[0, 1],
                    B,
                    &mut z(n),
                    &mut v(m),
                    &mut z(m),
                )
            });
            run("irfftn_u", &a, || {
                irfftn_u(
                    &zl(&[], n),
                    &zl(&[], m),
                    &[2, 2],
                    &[0, 1],
                    B,
                    &mut vec![0.0; n],
                    &mut vec![0.0; m],
                    &mut z(m),
                )
            });
            let kinds = [AxisKind::Fourier(F), AxisKind::None];
            run("transform_axes_u", &a, || {
                transform_axes_u(
                    &zl(&[], n),
                    &zl(&[], m),
                    &[2, 2],
                    &kinds,
                    B,
                    &mut z(n),
                    &mut v(m),
                    &mut z(m),
                )
            });
            run("fft_batch_u", &a, || {
                fft_batch_u(
                    &zl(&[], n),
                    &zl(&[], m),
                    &[0, n, m],
                    F,
                    B,
                    &mut z(n),
                    &mut v(m),
                    &mut z(m),
                )
            });
        }
    }
}

#[test]
fn empty_and_wrong_length_lists_three() {
    for n in [0, 1, 2, 3, 5] {
        for m in [0, 1, 3, 4, 7] {
            let a = [f(n), f(m)];
            run("fftfreq", &a, || fftfreq(0.5, &mut vec![0.0; n]));
            run("rfftfreq", &a, || rfftfreq(m, 0.5, &mut vec![0.0; n]));
            run("hartley", &a, || hartley(&rl(&[], n), B, &mut vec![0.0; m]));
            run("inverse_hartley", &a, || {
                inverse_hartley(&rl(&[], n), B, &mut vec![0.0; m])
            });
            run("hartley_u", &a, || {
                hartley_u(
                    &rl(&[], n),
                    &rl(&[], m),
                    B,
                    &mut vec![0.0; n],
                    &mut vec![0.0; m],
                )
            });
            run("mdct", &a, || {
                mdct(&rl(&[], n), &rl(&[], m), &mut vec![0.0; m])
            });
            run("imdct", &a, || {
                imdct(&rl(&[], n), &rl(&[], m), &mut vec![0.0; m])
            });
            run("walsh_hadamard", &a, || {
                walsh_hadamard(&rl(&[], n), WalshOrder::Natural, B, &mut vec![0.0; m])
            });
            run("inverse_walsh_hadamard", &a, || {
                inverse_walsh_hadamard(&rl(&[], n), WalshOrder::Sequency, B, &mut vec![0.0; m])
            });
            run("fftshift", &a, || fftshift(&mut vec![0.0; n], &[m], &[0]));
            run("ifftshift", &a, || ifftshift(&mut vec![0.0; n], &[m], &[0]));
        }
    }
}
