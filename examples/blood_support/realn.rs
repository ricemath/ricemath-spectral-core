//! Embedded replay inputs for the functions of `realn`. Results are always computed by the Rust library.
use core::fmt::Write as _;
use ricemath_spectral_core::{
    Complex, ComplexVariance, Norm, irfftn, irfftn_scratch_len, irfftn_u, rfftn, rfftn_scratch_len,
    rfftn_u,
};

const NORMS: [(Norm, &str); 3] = [
    (Norm::Backward, "backward"),
    (Norm::Ortho, "ortho"),
    (Norm::Forward, "forward"),
];
/// Shapes with the axes that the cases transform; the last axis is the real one.
const LAYOUTS: [(&[usize], &[usize]); 6] = [
    (&[4], &[0]),
    (&[5], &[0]),
    (&[3, 4], &[0, 1]),
    (&[3, 4], &[1, 0]),
    (&[2, 3, 4], &[0, 2]),
    (&[1, 6], &[0, 1]),
];

fn list(v: &[usize]) -> String {
    v.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

/// The items of the real array and of the half spectrum for a valid layout.
fn sizes(shape: &[usize], axes: &[usize]) -> (usize, usize) {
    let total: usize = shape.iter().product();
    let n = axes
        .last()
        .and_then(|&a| shape.get(a))
        .copied()
        .unwrap_or(1);
    (total, total / n * (n / 2 + 1))
}

/// Writes the lines of one precision: the helpers take the type, the digit count and the name.
macro_rules! precision {
    ($m:ident, $t:ty, $hex:literal, $suffix:literal) => {
        mod $m {
            use super::*;

            fn hx(v: $t) -> String {
                format!(concat!("{:0", $hex, "x}"), v.to_bits())
            }

            fn cx(v: &[Complex<$t>]) -> String {
                v.iter()
                    .flat_map(|c| [hx(c.re), hx(c.im)])
                    .collect::<Vec<_>>()
                    .join(",")
            }

            fn vx(v: &[ComplexVariance<$t>]) -> String {
                v.iter()
                    .flat_map(|c| [hx(c.re), hx(c.im), hx(c.covariance)])
                    .collect::<Vec<_>>()
                    .join(",")
            }

            fn fx(v: &[$t]) -> String {
                v.iter().map(|&a| hx(a)).collect::<Vec<_>>().join(",")
            }

            /// A sample `i` of a test signal; the values are exact in both widths.
            fn sample(i: usize) -> ($t, $t) {
                let a = <$t>::from(u8::try_from((i * 7 + 3) % 11).unwrap_or(0)) * 0.25 - 1.0;
                let b = <$t>::from(u8::try_from((i * 5 + 1) % 7).unwrap_or(0)) * 0.5 - 1.0;
                (a, b)
            }

            fn reals(n: usize) -> Vec<$t> {
                (0..n).map(|i| sample(i).0).collect()
            }

            fn spectrum(n: usize) -> Vec<Complex<$t>> {
                (0..n)
                    .map(|i| Complex::new(sample(i).0, sample(i).1))
                    .collect()
            }

            fn with_nan(mut v: Vec<$t>, at: usize) -> Vec<$t> {
                if let Some(s) = v.get_mut(at) {
                    *s = <$t>::NAN;
                }
                v
            }

            fn deviations(n: usize) -> Vec<$t> {
                (0..n).map(|i| sample(i).0.abs() + 0.25).collect()
            }

            fn complex_deviations(n: usize) -> Vec<Complex<$t>> {
                (0..n)
                    .map(|i| Complex::new(sample(i).0.abs() + 0.25, sample(i).1.abs()))
                    .collect()
            }

            pub(super) fn all(t: &mut String) -> core::fmt::Result {
                if $suffix.is_empty() {
                    lengths(t)?;
                }
                forward(t)?;
                forward_u(t)?;
                inverse(t)?;
                inverse_u(t)
            }

            fn lengths(t: &mut String) -> core::fmt::Result {
                let all: [(&[usize], &[usize]); 7] = [
                    (&[3, 4], &[0, 1]),
                    (&[4], &[0]),
                    (&[3], &[5]),
                    (&[5, 6], &[1]),
                    (&[4], &[]),
                    (&[], &[]),
                    (&[usize::MAX], &[0]),
                ];
                for (shape, axes) in all {
                    let (s, a) = (list(shape), list(axes));
                    writeln!(
                        t,
                        "rfftn_scratch_len\t{s}\t{a}\t{}",
                        rfftn_scratch_len(shape, axes)
                    )?;
                    writeln!(
                        t,
                        "irfftn_scratch_len\t{s}\t{a}\t{}",
                        irfftn_scratch_len(shape, axes)
                    )?;
                }
                Ok(())
            }

            fn forward(t: &mut String) -> core::fmt::Result {
                for (i, (shape, axes)) in LAYOUTS.into_iter().enumerate() {
                    let (n, half) = sizes(shape, axes);
                    for (m, mn) in NORMS.into_iter().take(if i < 2 { 3 } else { 1 }) {
                        let s = rfftn_scratch_len(shape, axes);
                        line(t, &reals(n), (shape, axes), (mn, m), (half, s))?;
                    }
                }
                let x = reals(12);
                let s = rfftn_scratch_len(&[3, 4], &[0, 1]);
                let nm = ("backward", Norm::Backward);
                line(t, &x, (&[3, 4], &[0, 0]), nm, (12, s))?;
                line(t, &x, (&[3, 4], &[2]), nm, (12, s))?;
                line(t, &x, (&[3, 4], &[]), nm, (12, s))?;
                line(t, &x, (&[3, 0], &[0]), nm, (12, s))?;
                line(t, &[], (&[4_294_967_296], &[0]), nm, (0, 0))?;
                line(t, &[], (&[1 << 31, 1 << 31, 1 << 31], &[0]), nm, (0, 0))?;
                line(
                    t,
                    x.get(..11).unwrap_or(&[]),
                    (&[3, 4], &[0, 1]),
                    nm,
                    (9, s),
                )?;
                line(t, &x, (&[3, 4], &[0, 1]), nm, (8, s))?;
                line(t, &x, (&[3, 4], &[0, 1]), nm, (9, 3))?;
                line(t, &with_nan(reals(12), 3), (&[3, 4], &[0, 1]), nm, (9, s))?;
                line(t, &with_nan(reals(12), 3), (&[3, 4], &[0, 1]), nm, (9, 0))
            }

            fn line(
                t: &mut String,
                x: &[$t],
                (shape, axes): (&[usize], &[usize]),
                (mn, m): (&str, Norm),
                (out_len, scratch_len): (usize, usize),
            ) -> core::fmt::Result {
                let mut out = vec![Complex::<$t>::ZERO; out_len];
                let mut scratch = vec![Complex::<$t>::ZERO; scratch_len];
                let value = match rfftn(x, shape, axes, m, &mut out, &mut scratch) {
                    Err(e) => format!("error:{e}"),
                    Ok(()) => cx(&out),
                };
                writeln!(
                    t,
                    "rfftn{}\t{}\t{}\t{}\t{mn}\t{out_len}\t{scratch_len}\t{value}",
                    $suffix,
                    fx(x),
                    list(shape),
                    list(axes)
                )
            }

            fn forward_u(t: &mut String) -> core::fmt::Result {
                let ortho = ("ortho", Norm::Ortho);
                for (shape, axes) in LAYOUTS {
                    let (n, half) = sizes(shape, axes);
                    let s = rfftn_scratch_len(shape, axes);
                    let each = deviations(n);
                    for sd in [&each[..]] {
                        uline(t, (&reals(n), sd), (shape, axes), ortho, (half, half, s))?;
                    }
                }
                let x = reals(4);
                let sd = [1.0];
                let bk = ("backward", Norm::Backward);
                let fw = ("forward", Norm::Forward);
                let s = rfftn_scratch_len(&[2, 2], &[0, 1]);
                uline(t, (&x, &sd), (&[2, 2], &[0, 1]), bk, (4, 4, s))?;
                uline(t, (&x, &sd), (&[2, 2], &[1]), fw, (4, 4, s))?;
                uline(t, (&x, &sd), (&[2, 2], &[0, 0]), bk, (3, 3, s))?;
                uline(t, (&x, &[0.0; 3]), (&[2, 2], &[0]), bk, (4, 4, s))?;
                uline(t, (&x, &[-1.0]), (&[2, 2], &[0]), bk, (4, 4, s))?;
                uline(t, (&x, &[<$t>::INFINITY]), (&[2, 2], &[0]), bk, (4, 4, s))?;
                uline(t, (&x, &sd), (&[2, 2], &[0]), bk, (4, 3, s))?;
                uline(t, (&x, &sd), (&[2, 2], &[0]), bk, (3, 4, s))?;
                uline(t, (&x, &sd), (&[2, 2], &[0, 1]), bk, (4, 4, 2))?;
                uline(
                    t,
                    (&with_nan(reals(4), 1), &sd),
                    (&[2, 2], &[0]),
                    bk,
                    (4, 4, s),
                )
            }

            fn uline(
                t: &mut String,
                (x, std_dev): (&[$t], &[$t]),
                (shape, axes): (&[usize], &[usize]),
                (mn, m): (&str, Norm),
                (out_len, var_len, scratch_len): (usize, usize, usize),
            ) -> core::fmt::Result {
                let mut out = vec![Complex::<$t>::ZERO; out_len];
                let mut var = vec![ComplexVariance::<$t>::ZERO; var_len];
                let mut scratch = vec![Complex::<$t>::ZERO; scratch_len];
                let r = rfftn_u(x, std_dev, shape, axes, m, &mut out, &mut var, &mut scratch);
                let value = match r {
                    Err(e) => format!("error:{e}"),
                    Ok(()) => format!("{};{}", cx(&out), vx(&var)),
                };
                writeln!(
                    t,
                    "rfftn_u{}\t{}\t{}\t{}\t{}\t{mn}\t{out_len}\t{var_len}\t{scratch_len}\t{value}",
                    $suffix,
                    fx(x),
                    fx(std_dev),
                    list(shape),
                    list(axes)
                )
            }

            fn inverse(t: &mut String) -> core::fmt::Result {
                for (i, (shape, axes)) in LAYOUTS.into_iter().enumerate() {
                    let (n, half) = sizes(shape, axes);
                    for (m, mn) in NORMS.into_iter().take(if i < 2 { 3 } else { 1 }) {
                        let s = irfftn_scratch_len(shape, axes);
                        iline(t, &spectrum(half), (shape, axes), (mn, m), (n, s))?;
                    }
                }
                let x = spectrum(9);
                let s = irfftn_scratch_len(&[3, 4], &[0, 1]);
                let nm = ("backward", Norm::Backward);
                iline(t, &x, (&[3, 4], &[0, 0]), nm, (12, s))?;
                iline(t, &x, (&[3, 4], &[2]), nm, (12, s))?;
                iline(t, &x, (&[3, 4], &[]), nm, (12, s))?;
                iline(t, &x, (&[3, 0], &[0]), nm, (12, s))?;
                iline(t, &[], (&[4_294_967_296], &[0]), nm, (0, 0))?;
                iline(t, &[], (&[1 << 31, 1 << 31, 1 << 31], &[0]), nm, (0, 0))?;
                iline(
                    t,
                    x.get(..8).unwrap_or(&[]),
                    (&[3, 4], &[0, 1]),
                    nm,
                    (12, s),
                )?;
                iline(t, &x, (&[3, 4], &[0, 1]), nm, (11, s))?;
                iline(t, &x, (&[3, 4], &[0, 1]), nm, (12, 3))?;
                let mut bad = spectrum(9);
                if let Some(c) = bad.get_mut(2) {
                    c.im = <$t>::INFINITY;
                }
                iline(t, &bad, (&[3, 4], &[0, 1]), nm, (12, s))?;
                iline(t, &bad, (&[3, 4], &[0, 1]), nm, (12, 0))
            }

            fn iline(
                t: &mut String,
                x: &[Complex<$t>],
                (shape, axes): (&[usize], &[usize]),
                (mn, m): (&str, Norm),
                (out_len, scratch_len): (usize, usize),
            ) -> core::fmt::Result {
                let mut out = vec![0.0; out_len];
                let mut scratch = vec![Complex::<$t>::ZERO; scratch_len];
                let value = match irfftn(x, shape, axes, m, &mut out, &mut scratch) {
                    Err(e) => format!("error:{e}"),
                    Ok(()) => fx(&out),
                };
                writeln!(
                    t,
                    "irfftn{}\t{}\t{}\t{}\t{mn}\t{out_len}\t{scratch_len}\t{value}",
                    $suffix,
                    cx(x),
                    list(shape),
                    list(axes)
                )
            }

            fn inverse_u(t: &mut String) -> core::fmt::Result {
                let ortho = ("ortho", Norm::Ortho);
                for (shape, axes) in LAYOUTS {
                    let (n, half) = sizes(shape, axes);
                    let s = irfftn_scratch_len(shape, axes);
                    let each = complex_deviations(half);
                    for sd in [&each[..]] {
                        iuline(t, (&spectrum(half), sd), (shape, axes), ortho, (n, n, s))?;
                    }
                }
                let x = spectrum(4);
                let sd = [Complex::new(1.0, 0.0)];
                let bk = ("backward", Norm::Backward);
                let fw = ("forward", Norm::Forward);
                let s = irfftn_scratch_len(&[2, 2], &[0, 1]);
                iuline(t, (&x, &sd), (&[2, 2], &[0, 1]), bk, (4, 4, s))?;
                iuline(t, (&x, &sd), (&[2, 2], &[0, 1]), fw, (4, 4, s))?;
                iuline(t, (&x, &sd), (&[2, 2], &[0, 0]), bk, (4, 4, s))?;
                iuline(
                    t,
                    (&x, &[Complex::ZERO; 2]),
                    (&[2, 2], &[0, 1]),
                    bk,
                    (4, 4, s),
                )?;
                iuline(
                    t,
                    (&x, &[Complex::new(-1.0, 1.0)]),
                    (&[2, 2], &[0, 1]),
                    bk,
                    (4, 4, s),
                )?;
                iuline(
                    t,
                    (&x, &[Complex::new(1.0, <$t>::INFINITY)]),
                    (&[2, 2], &[0, 1]),
                    bk,
                    (4, 4, s),
                )?;
                iuline(t, (&x, &sd), (&[2, 2], &[0, 1]), bk, (3, 4, s))?;
                iuline(t, (&x, &sd), (&[2, 2], &[0, 1]), bk, (4, 3, s))?;
                iuline(t, (&x, &sd), (&[2, 2], &[0, 1]), bk, (4, 4, 2))?;
                iuline(t, (&spectrum(3), &sd), (&[2, 2], &[0, 1]), bk, (4, 4, s))?;
                let mut bad = spectrum(4);
                if let Some(c) = bad.get_mut(1) {
                    c.re = <$t>::NAN;
                }
                iuline(t, (&bad, &sd), (&[2, 2], &[0, 1]), bk, (4, 4, s))
            }

            fn iuline(
                t: &mut String,
                (x, std_dev): (&[Complex<$t>], &[Complex<$t>]),
                (shape, axes): (&[usize], &[usize]),
                (mn, m): (&str, Norm),
                (out_len, sd_len, scratch_len): (usize, usize, usize),
            ) -> core::fmt::Result {
                let mut out = vec![0.0; out_len];
                let mut sd = vec![0.0; sd_len];
                let mut scratch = vec![Complex::<$t>::ZERO; scratch_len];
                let r = irfftn_u(x, std_dev, shape, axes, m, &mut out, &mut sd, &mut scratch);
                let value = match r {
                    Err(e) => format!("error:{e}"),
                    Ok(()) => format!("{};{}", fx(&out), fx(&sd)),
                };
                writeln!(
                    t,
                    "irfftn_u{}\t{}\t{}\t{}\t{}\t{mn}\t{out_len}\t{sd_len}\t{scratch_len}\t{value}",
                    $suffix,
                    cx(x),
                    cx(std_dev),
                    list(shape),
                    list(axes)
                )
            }
        }
    };
}

precision!(p64, f64, "16", "");
precision!(p32, f32, "8", "_f32");

pub(super) fn append(t: &mut String) -> core::fmt::Result {
    p64::all(t)?;
    p32::all(t)
}
