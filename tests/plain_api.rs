//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.

use core::fmt::Debug;
use ricemath_spectral_core::*;
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

type Z = Complex<f64>;
type Done<T> = (Result<(), Error>, Vec<T>);
type Pair = (Result<(), Error>, Vec<f64>, Result<(), Error>, Vec<f64>);

/// A small index as a number.
fn f(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap())
}

/// Numbers that are not round: only `+`, `-` and `*`, so the bits are the same on each computer.
fn xs(n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| 0.37 + 1.13 * f(i) - 0.071 * f(i * i))
        .collect()
}

fn zs(n: usize) -> Vec<Z> {
    (0..n)
        .map(|i| Z {
            re: 0.37 + 1.13 * f(i) - 0.071 * f(i * i),
            im: 0.91 - 0.43 * f(i) + 0.029 * f(i * i),
        })
        .collect()
}

fn sd(n: usize) -> Vec<f64> {
    (0..n).map(|i| 0.013 + 0.0071 * f(i)).collect()
}

fn zd(n: usize) -> Vec<Z> {
    sd(n)
        .into_iter()
        .map(|s| Z {
            re: s,
            im: 0.5 * s + 0.003,
        })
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

const B: Norm = Norm::Backward;
const F: Direction = Direction::Forward;

fn fft_run(x: &[Z], d: Direction, norm: Norm) -> Done<Z> {
    let mut out = vec![zero(); x.len()];
    let mut s = vec![zero(); fft_scratch_len(x.len())];
    (fft(x, d, norm, &mut out, &mut s), out)
}

fn fft_u_run(
    x: &[Z],
    e: &[Z],
    d: Direction,
    norm: Norm,
) -> (Result<(), Error>, Vec<Z>, Vec<ComplexVariance<f64>>) {
    let mut out = vec![zero(); x.len()];
    let mut v = vec![var0(); x.len()];
    let mut s = vec![zero(); fft_scratch_len(x.len())];
    (fft_u(x, e, d, norm, &mut out, &mut v, &mut s), out, v)
}

fn dft_direct_run(x: &[Z], d: Direction, norm: Norm) -> Done<Z> {
    let mut out = vec![zero(); x.len()];
    (dft_direct(x, d, norm, &mut out), out)
}

fn dft_direct_u_run(x: &[Z], e: &[Z]) -> (Result<(), Error>, Vec<Z>, Vec<ComplexVariance<f64>>) {
    let mut out = vec![zero(); x.len()];
    let mut v = vec![var0(); x.len()];
    (dft_direct_u(x, e, F, B, &mut out, &mut v), out, v)
}

fn rfft_run(x: &[f64], norm: Norm) -> Done<Z> {
    let mut out = vec![zero(); x.len() / 2 + 1];
    let mut s = vec![zero(); fft_scratch_len(x.len())];
    (rfft(x, norm, &mut out, &mut s), out)
}

fn rfft_u_run(x: &[f64], e: &[f64]) -> (Result<(), Error>, Vec<Z>, Vec<ComplexVariance<f64>>) {
    let mut out = vec![zero(); x.len() / 2 + 1];
    let mut v = vec![var0(); x.len() / 2 + 1];
    let mut s = vec![zero(); fft_scratch_len(x.len())];
    (rfft_u(x, e, B, &mut out, &mut v, &mut s), out, v)
}

fn irfft_run(x: &[Z], n: usize, norm: Norm) -> Done<f64> {
    let mut out = vec![0.0; n];
    let mut s = vec![zero(); fft_scratch_len(n)];
    (irfft(x, norm, &mut out, &mut s), out)
}

fn irfft_u_run(x: &[Z], e: &[Z], n: usize) -> (Result<(), Error>, Vec<f64>, Vec<f64>) {
    let mut out = vec![0.0; n];
    let mut o = vec![0.0; n];
    let mut s = vec![zero(); fft_scratch_len(n)];
    (irfft_u(x, e, B, &mut out, &mut o, &mut s), out, o)
}

fn real_run(x: &[f64], kind: RealKind, inverse: bool) -> Done<f64> {
    let mut out = vec![0.0; x.len()];
    let mut s = vec![zero(); real_scratch_len(x.len(), kind)];
    let r = if inverse {
        inverse_real_transform(x, kind, B, &mut out, &mut s)
    } else {
        real_transform(x, kind, B, &mut out, &mut s)
    };
    (r, out)
}

fn real_u_run(x: &[f64], e: &[f64], kind: RealKind) -> (Result<(), Error>, Vec<f64>, Vec<f64>) {
    let mut out = vec![0.0; x.len()];
    let mut o = vec![0.0; x.len()];
    let mut s = vec![zero(); real_scratch_len(x.len(), kind)];
    (
        real_transform_u(x, e, kind, B, &mut out, &mut o, &mut s),
        out,
        o,
    )
}

fn fftn_run(x: &[Z], shape: &[usize], axes: &[usize], d: Direction) -> Done<Z> {
    let mut out = vec![zero(); x.len()];
    let mut s = vec![zero(); fftn_scratch_len(shape, axes)];
    (fftn(x, shape, axes, d, B, &mut out, &mut s), out)
}

fn fftn_u_run(
    x: &[Z],
    e: &[Z],
    shape: &[usize],
    axes: &[usize],
) -> (Result<(), Error>, Vec<Z>, Vec<ComplexVariance<f64>>) {
    let mut out = vec![zero(); x.len()];
    let mut v = vec![var0(); x.len()];
    let mut s = vec![zero(); fftn_scratch_len(shape, axes)];
    (
        fftn_u(x, e, shape, axes, (F, B), &mut out, &mut v, &mut s),
        out,
        v,
    )
}

fn rfftn_run(x: &[f64], shape: &[usize], axes: &[usize], m: usize) -> Done<Z> {
    let mut out = vec![zero(); m];
    let mut s = vec![zero(); rfftn_scratch_len(shape, axes)];
    (rfftn(x, shape, axes, B, &mut out, &mut s), out)
}

fn rfftn_u_run(
    x: &[f64],
    e: &[f64],
    shape: &[usize],
    axes: &[usize],
    m: usize,
) -> (Result<(), Error>, Vec<Z>, Vec<ComplexVariance<f64>>) {
    let mut out = vec![zero(); m];
    let mut v = vec![var0(); m];
    let mut s = vec![zero(); rfftn_scratch_len(shape, axes)];
    (
        rfftn_u(x, e, shape, axes, B, &mut out, &mut v, &mut s),
        out,
        v,
    )
}

fn irfftn_run(x: &[Z], shape: &[usize], axes: &[usize], n: usize) -> Done<f64> {
    let mut out = vec![0.0; n];
    let mut s = vec![zero(); irfftn_scratch_len(shape, axes)];
    (irfftn(x, shape, axes, B, &mut out, &mut s), out)
}

fn irfftn_u_run(
    x: &[Z],
    e: &[Z],
    shape: &[usize],
    axes: &[usize],
    n: usize,
) -> (Result<(), Error>, Vec<f64>, Vec<f64>) {
    let mut out = vec![0.0; n];
    let mut o = vec![0.0; n];
    let mut s = vec![zero(); irfftn_scratch_len(shape, axes)];
    (
        irfftn_u(x, e, shape, axes, B, &mut out, &mut o, &mut s),
        out,
        o,
    )
}

fn transform_axes_run(x: &[Z], shape: &[usize], kinds: &[AxisKind]) -> Done<Z> {
    let mut out = vec![zero(); x.len()];
    let mut s = vec![zero(); transform_axes_scratch_len(shape, kinds)];
    (transform_axes(x, shape, kinds, B, &mut out, &mut s), out)
}

fn transform_axes_u_run(
    x: &[Z],
    e: &[Z],
    shape: &[usize],
    kinds: &[AxisKind],
) -> (Result<(), Error>, Vec<Z>, Vec<ComplexVariance<f64>>) {
    let mut out = vec![zero(); x.len()];
    let mut v = vec![var0(); x.len()];
    let mut s = vec![zero(); transform_axes_scratch_len(shape, kinds)];
    (
        transform_axes_u(x, e, shape, kinds, B, &mut out, &mut v, &mut s),
        out,
        v,
    )
}

fn fft_batch_run(x: &[Z], offsets: &[usize]) -> Done<Z> {
    let mut out = vec![zero(); x.len()];
    let mut s = vec![zero(); fft_batch_scratch_len(offsets)];
    (fft_batch(x, offsets, F, B, &mut out, &mut s), out)
}

fn fft_batch_u_run(
    x: &[Z],
    e: &[Z],
    offsets: &[usize],
) -> (Result<(), Error>, Vec<Z>, Vec<ComplexVariance<f64>>) {
    let mut out = vec![zero(); x.len()];
    let mut v = vec![var0(); x.len()];
    let mut s = vec![zero(); fft_batch_scratch_len(offsets)];
    (
        fft_batch_u(x, e, offsets, F, B, &mut out, &mut v, &mut s),
        out,
        v,
    )
}

fn freq_run(n: usize, spacing: f64) -> Pair {
    let mut a = vec![0.0; n];
    let mut b = vec![0.0; n / 2 + 1];
    (fftfreq(spacing, &mut a), a, rfftfreq(n, spacing, &mut b), b)
}

fn shift_run(shape: &[usize], axes: &[usize]) -> Pair {
    let n: usize = shape.iter().product();
    let (mut a, mut b) = (xs(n), xs(n));
    (
        fftshift(&mut a, shape, axes),
        a,
        ifftshift(&mut b, shape, axes),
        b,
    )
}

fn hartley_run(x: &[f64], norm: Norm, inverse: bool) -> Done<f64> {
    let mut out = vec![0.0; x.len()];
    let r = if inverse {
        inverse_hartley(x, norm, &mut out)
    } else {
        hartley(x, norm, &mut out)
    };
    (r, out)
}

fn hartley_u_run(x: &[f64], e: &[f64]) -> (Result<(), Error>, Vec<f64>, Vec<f64>) {
    let mut out = vec![0.0; x.len()];
    let mut o = vec![0.0; x.len()];
    (hartley_u(x, e, B, &mut out, &mut o), out, o)
}

fn mdct_run(x: &[f64], window: &[f64]) -> Done<f64> {
    let mut out = vec![0.0; x.len() / 2];
    (mdct(x, window, &mut out), out)
}

fn imdct_run(x: &[f64], window: &[f64]) -> Done<f64> {
    let mut out = vec![0.0; 2 * x.len()];
    (imdct(x, window, &mut out), out)
}

fn walsh_run(x: &[f64], order: WalshOrder, norm: Norm, inverse: bool) -> Done<f64> {
    let mut out = vec![0.0; x.len()];
    let r = if inverse {
        inverse_walsh_hadamard(x, order, norm, &mut out)
    } else {
        walsh_hadamard(x, order, norm, &mut out)
    };
    (r, out)
}

fn first_calls() -> Vec<(&'static str, String)> {
    pins! {
        fft_scratch_len(12);
        fft_scratch_len(97);
        next_fast_len(97);
        next_fast_len(1031);
        fft_run(&zs(8), F, B);
        fft_run(&zs(12), F, Norm::Ortho);
        fft_run(&zs(97), Direction::Inverse, Norm::Forward);
        fft_run(&zs(30), F, B);
        fft_run(&zs(1), F, B);
        fft_u_run(&zs(7), &zd(7), F, B);
        fft_u_run(&zs(16), &zd(16), Direction::Inverse, Norm::Ortho);
        dft_direct_run(&zs(9), F, B);
        dft_direct_run(&zs(10), Direction::Inverse, Norm::Ortho);
        dft_direct_u_run(&zs(6), &zd(6));
        rfft_run(&xs(10), B);
        rfft_run(&xs(9), Norm::Ortho);
        rfft_u_run(&xs(8), &sd(8));
        irfft_run(&zs(6), 10, B);
        irfft_run(&zs(5), 9, Norm::Ortho);
        irfft_u_run(&zs(5), &zd(5), 8);
        real_scratch_len(10, RealKind::Dct2);
        real_scratch_len(7, RealKind::Dct4);
        real_run(&xs(8), RealKind::Dct1, false);
        real_run(&xs(9), RealKind::Dct2, false);
        real_run(&xs(9), RealKind::Dct3, false);
        real_run(&xs(10), RealKind::Dct4, false);
        real_run(&xs(9), RealKind::Dct2, true);
        real_run(&xs(10), RealKind::Dct4, true);
        real_u_run(&xs(9), &sd(9), RealKind::Dct2);
        real_u_run(&xs(8), &sd(8), RealKind::Dct1);
    }
    .to_vec()
}

fn other_calls() -> Vec<(&'static str, String)> {
    let shape = [3, 4, 5];
    let kinds = [
        AxisKind::Fourier(F),
        AxisKind::Real(RealKind::Dct2),
        AxisKind::None,
    ];
    pins! {
        fftn_scratch_len(&shape, &[0, 2]);
        rfftn_scratch_len(&shape, &[0, 1, 2]);
        irfftn_scratch_len(&shape, &[0, 1, 2]);
        fftn_run(&zs(60), &shape, &[0, 2], F);
        fftn_run(&zs(60), &shape, &[0, 1, 2], Direction::Inverse);
        fftn_u_run(&zs(12), &zd(12), &[3, 4], &[0, 1]);
        rfftn_run(&xs(60), &shape, &[0, 1, 2], 36);
        rfftn_u_run(&xs(12), &sd(12), &[3, 4], &[0, 1], 9);
        irfftn_run(&zs(36), &shape, &[0, 1, 2], 60);
        irfftn_u_run(&zs(9), &zd(9), &[3, 4], &[0, 1], 12);
        transform_axes_scratch_len(&shape, &kinds);
        transform_axes_run(&zs(60), &shape, &kinds);
        transform_axes_u_run(&zs(12), &zd(12), &[3, 4], &kinds[..2]);
        fft_batch_scratch_len(&[0, 4, 11, 12]);
        fft_batch_run(&zs(12), &[0, 4, 11, 12]);
        fft_batch_u_run(&zs(12), &zd(12), &[0, 4, 11, 12]);
        freq_run(7, 0.13);
        freq_run(10, 3.7e-3);
        shift_run(&[3, 4], &[0, 1]);
        shift_run(&[5], &[0]);
        hartley_run(&xs(7), B, false);
        hartley_run(&xs(8), Norm::Ortho, true);
        hartley_u_run(&xs(6), &sd(6));
        mdct_run(&xs(8), &xs(8).iter().map(|v| 0.01 * v).collect::<Vec<_>>());
        imdct_run(&xs(4), &xs(8).iter().map(|v| 0.02 * v).collect::<Vec<_>>());
        walsh_run(&xs(8), WalshOrder::Natural, B, false);
        walsh_run(&xs(16), WalshOrder::Sequency, Norm::Ortho, false);
        walsh_run(&xs(8), WalshOrder::Sequency, B, true);
        polar(Z { re: 3.1, im: -4.3 }, ComplexVariance { re: 0.011, im: 0.017, covariance: 0.002 });
        polar(Z { re: -0.37, im: 0.91 }, ComplexVariance { re: 0.0031, im: 0.0013, covariance: -0.0004 });
        polar(Z { re: 0.0, im: 0.0 }, var0());
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [first_calls(), other_calls()].concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}
