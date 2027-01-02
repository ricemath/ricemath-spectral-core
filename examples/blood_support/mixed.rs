//! Embedded replay inputs for the functions of `mixed`. Results are always computed by the Rust library.
use core::fmt::Write as _;
use ricemath_spectral_core::{
    AxisKind, Complex, ComplexVariance, Direction, Norm, RealKind, fft_batch,
    fft_batch_scratch_len, fft_batch_u, transform_axes, transform_axes_scratch_len,
    transform_axes_u,
};

const NORMS: [(Norm, &str); 3] = [
    (Norm::Backward, "backward"),
    (Norm::Ortho, "ortho"),
    (Norm::Forward, "forward"),
];

const NONE: AxisKind = AxisKind::None;
const FWD: AxisKind = AxisKind::Fourier(Direction::Forward);
const INV: AxisKind = AxisKind::Fourier(Direction::Inverse);

/// The name of a kind in the table: `none`, `fourier-forward`, `fourier-inverse`, `dct1` ...
fn kind_name(k: AxisKind) -> &'static str {
    match k {
        AxisKind::None => "none",
        AxisKind::Fourier(Direction::Forward) => "fourier-forward",
        AxisKind::Fourier(Direction::Inverse) => "fourier-inverse",
        AxisKind::Real(r) => match r {
            RealKind::Dct1 => "dct1",
            RealKind::Dct2 => "dct2",
            RealKind::Dct3 => "dct3",
            RealKind::Dct4 => "dct4",
            RealKind::Dst1 => "dst1",
            RealKind::Dst2 => "dst2",
            RealKind::Dst3 => "dst3",
            RealKind::Dst4 => "dst4",
            RealKind::Dct5 => "dct5",
            _ => "dst5",
        },
    }
}

fn list(v: &[usize]) -> String {
    v.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

fn kinds_text(v: &[AxisKind]) -> String {
    v.iter()
        .map(|&k| kind_name(k))
        .collect::<Vec<_>>()
        .join(",")
}

/// Shapes with the kinds that the cases transform.
const LAYOUTS: [(&[usize], &[AxisKind]); 10] = [
    (&[2, 2], &[FWD, AxisKind::Real(RealKind::Dct2)]),
    (&[3, 4], &[NONE, FWD]),
    (&[4], &[AxisKind::Real(RealKind::Dct2)]),
    (&[5], &[AxisKind::Real(RealKind::Dst1)]),
    (
        &[3, 4],
        &[
            AxisKind::Real(RealKind::Dct3),
            AxisKind::Real(RealKind::Dst2),
        ],
    ),
    (&[6], &[AxisKind::Real(RealKind::Dct1)]),
    (&[4], &[AxisKind::Real(RealKind::Dst4)]),
    (
        &[2, 3],
        &[
            AxisKind::Real(RealKind::Dct4),
            AxisKind::Real(RealKind::Dst3),
        ],
    ),
    (&[7], &[INV]),
    (
        &[3, 2],
        &[
            AxisKind::Real(RealKind::Dst2),
            AxisKind::Real(RealKind::Dct1),
        ],
    ),
];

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

            /// A sample `i` of a test signal; the values are exact in both widths.
            fn sample(i: usize) -> ($t, $t) {
                let a = <$t>::from(u8::try_from((i * 7 + 3) % 11).unwrap_or(0)) * 0.25 - 1.0;
                let b = <$t>::from(u8::try_from((i * 5 + 1) % 7).unwrap_or(0)) * 0.5 - 1.0;
                (a, b)
            }

            fn signal(n: usize) -> Vec<Complex<$t>> {
                (0..n)
                    .map(|i| Complex::new(sample(i).0, sample(i).1))
                    .collect()
            }

            pub(super) fn transforms(t: &mut String) -> core::fmt::Result {
                for (shape, kinds) in LAYOUTS {
                    let n: usize = shape.iter().product();
                    for (m, mn) in NORMS {
                        let s = transform_axes_scratch_len(shape, kinds);
                        line(t, &signal(n), (shape, kinds), (mn, m), (n, s))?;
                    }
                }
                let x = signal(12);
                let mut bad = signal(12);
                if let Some(v) = bad.get_mut(3) {
                    *v = Complex::new(<$t>::NAN, 0.0);
                }
                let s = transform_axes_scratch_len(&[3, 4], &[NONE, FWD]);
                let ok = ("backward", Norm::Backward);
                let dct5 = AxisKind::Real(RealKind::Dct5);
                let dct1 = AxisKind::Real(RealKind::Dct1);
                line(t, &x, (&[3, 4], &[FWD]), ok, (12, s))?;
                line(t, &x, (&[3, 0], &[NONE, FWD]), ok, (12, s))?;
                line(t, &[], (&[4_294_967_296], &[FWD]), ok, (0, 0))?;
                line(
                    t,
                    &[],
                    (&[1 << 31, 1 << 31, 1 << 31], &[NONE, NONE, NONE]),
                    ok,
                    (0, 0),
                )?;
                line(t, &[], (&[1], &[dct1]), ok, (0, 0))?;
                line(t, &[], (&[4], &[dct5]), ok, (0, 0))?;
                line(
                    t,
                    &[],
                    (&[2_147_483_648], &[AxisKind::Real(RealKind::Dct2)]),
                    ok,
                    (0, 0),
                )?;
                line(
                    t,
                    x.get(..11).unwrap_or(&[]),
                    (&[3, 4], &[NONE, FWD]),
                    ok,
                    (12, s),
                )?;
                line(t, &x, (&[3, 4], &[NONE, FWD]), ok, (11, s))?;
                line(t, &x, (&[3, 4], &[NONE, FWD]), ok, (12, 3))?;
                line(t, &bad, (&[3, 4], &[NONE, FWD]), ok, (12, s))?;
                line(t, &bad, (&[3, 4], &[NONE, FWD]), ok, (12, 0))?;
                if $suffix.is_empty() {
                    for (shape, kinds) in [
                        (&[3, 4][..], &[NONE, FWD][..]),
                        (&[4], &[AxisKind::Real(RealKind::Dct2)]),
                        (&[3, 4], &[NONE, NONE]),
                        (&[3], &[FWD, FWD]),
                        (&[], &[]),
                    ] {
                        writeln!(
                            t,
                            "transform_axes_scratch_len\t{}\t{}\t{}",
                            list(shape),
                            kinds_text(kinds),
                            transform_axes_scratch_len(shape, kinds)
                        )?;
                    }
                    writeln!(
                        t,
                        "transform_axes_scratch_len\t{}\tfourier-forward\t{}",
                        usize::MAX,
                        transform_axes_scratch_len(&[usize::MAX], &[FWD])
                    )?;
                }
                Ok(())
            }


            pub(super) fn uncertain(t: &mut String) -> core::fmt::Result {
                for (i, (shape, kinds)) in LAYOUTS.iter().enumerate() {
                    let n: usize = shape.iter().product();
                    for (m, mn) in NORMS {
                        let s = transform_axes_scratch_len(shape, kinds);
                        let sd: Vec<Complex<$t>> = if i % 2 == 0 {
                            vec![Complex::new(0.5, 0.25)]
                        } else {
                            (0..n)
                                .map(|j| Complex::new(sample(j).0.abs() * 0.5, sample(j).1.abs()))
                                .collect()
                        };
                        u_line(t, (&signal(n), &sd), (shape, kinds), (mn, m), (n, n, s))?;
                    }
                }
                let x = signal(4);
                let one = [Complex::new(1.0, 0.0)];
                let lay: (&[usize], &[AxisKind]) = (&[2, 2], &[FWD, NONE]);
                let s = transform_axes_scratch_len(lay.0, lay.1);
                let ok = ("backward", Norm::Backward);
                let sd3 = [Complex::new(1.0, 0.0); 3];
                let neg = [Complex::new(-1.0, 0.0)];
                let nan = [Complex::new(1.0, <$t>::NAN)];
                let mut bad = signal(4);
                if let Some(v) = bad.get_mut(1) {
                    *v = Complex::new(<$t>::NAN, 0.0);
                }
                let big = [Complex::new(<$t>::MAX, 0.0); 4];
                let huge = [Complex::new(<$t>::MAX, <$t>::MAX)];
                u_line(t, (&x, &one), lay, ok, (4, 4, s))?;
                u_line(t, (&x, &one), (&[2, 2], &[FWD]), ok, (4, 4, s))?;
                u_line(t, (&x, &sd3), lay, ok, (4, 4, s))?;
                u_line(t, (&x, &neg), lay, ok, (4, 4, s))?;
                u_line(t, (&x, &nan), lay, ok, (4, 4, s))?;
                u_line(t, (&x, &one), lay, ok, (4, 3, s))?;
                u_line(t, (&x, &one), lay, ok, (4, 4, 3))?;
                u_line(t, (&x, &one), lay, ok, (3, 4, s))?;
                u_line(t, (x.get(..3).unwrap_or(&[]), &one), lay, ok, (4, 4, s))?;
                u_line(t, (&bad, &one), lay, ok, (4, 4, s))?;
                u_line(t, (&x, &one), (&[2, 2], &[NONE, AxisKind::Real(RealKind::Dct5)]), ok, (4, 4, s))?;
                u_line(t, (&[], &one), (&[4_294_967_296], &[FWD]), ok, (0, 0, 0))?;
                u_line(t, (&big, &one), lay, ok, (4, 4, s))?;
                u_line(t, (&x, &huge), lay, ok, (4, 4, s))?;
                Ok(())
            }

            fn u_line(
                t: &mut String,
                (x, sd): (&[Complex<$t>], &[Complex<$t>]),
                (shape, kinds): (&[usize], &[AxisKind]),
                (mn, m): (&str, Norm),
                (out_len, var_len, scratch_len): (usize, usize, usize),
            ) -> core::fmt::Result {
                let mut out = vec![Complex::<$t>::ZERO; out_len];
                let mut var = vec![ComplexVariance::<$t>::ZERO; var_len];
                let mut scratch = vec![Complex::<$t>::ZERO; scratch_len];
                let value = match transform_axes_u(
                    x, sd, shape, kinds, m, &mut out, &mut var, &mut scratch,
                ) {
                    Err(e) => format!("error:{e}"),
                    Ok(()) => format!(
                        "{};{}",
                        cx(&out),
                        var.iter()
                            .flat_map(|v| [hx(v.re), hx(v.im), hx(v.covariance)])
                            .collect::<Vec<_>>()
                            .join(",")
                    ),
                };
                writeln!(
                    t,
                    "transform_axes_u{}\t{}\t{}\t{}\t{}\t{mn}\t{out_len}\t{var_len}\t{scratch_len}\t{value}",
                    $suffix,
                    cx(x),
                    cx(sd),
                    list(shape),
                    kinds_text(kinds)
                )
            }

            fn dir_name(d: Direction) -> &'static str {
                if d == Direction::Forward { "forward" } else { "inverse" }
            }

            pub(super) fn batches(t: &mut String) -> core::fmt::Result {
                let x = signal(9);
                let sd_all: Vec<Complex<$t>> = (0..9)
                    .map(|j| Complex::new(sample(j).0.abs() * 0.5, sample(j).1.abs()))
                    .collect();
                let one = [Complex::new(0.5, 0.25)];
                let rows: [&[usize]; 5] = [&[0, 2, 2, 9], &[0, 9], &[0, 4, 5, 9], &[0, 0, 9], &[0, 1, 2, 3, 9]];
                for offs in rows {
                    let s = fft_batch_scratch_len(offs);
                    for (m, mn) in NORMS {
                        for d in [Direction::Forward, Direction::Inverse] {
                            b_line(t, &x, offs, (d, (mn, m)), (9, s))?;
                        }
                        let sd: &[Complex<$t>] = if offs.len() % 2 == 0 { &one } else { &sd_all };
                        bu_line(t, (&x, sd), offs, (Direction::Forward, (mn, m)), (9, 9, s))?;
                    }
                }
                let ok = (Direction::Forward, ("backward", Norm::Backward));
                let s = fft_batch_scratch_len(&[0, 4, 9]);
                let mut bad = signal(9);
                if let Some(v) = bad.get_mut(2) {
                    *v = Complex::new(<$t>::NAN, 0.0);
                }
                let bads: [&[usize]; 5] = [&[1, 9], &[0, 8], &[5, 2, 9], &[0, 6, 4, 9], &[]];
                for offs in bads {
                    b_line(t, &x, offs, ok, (9, s))?;
                }
                b_line(t, &x, &[0, 4, 9], ok, (8, s))?;
                b_line(t, &x, &[0, 4, 9], ok, (9, 1))?;
                b_line(t, &bad, &[0, 4, 9], ok, (9, s))?;
                b_line(t, &[], &[0, 0], ok, (0, 0))?;
                b_line(t, &[], &[0], ok, (0, 0))?;
                let neg = [Complex::new(-1.0, 0.0)];
                let nan = [Complex::new(1.0, <$t>::NAN)];
                let sd2 = [Complex::new(1.0, 0.0); 2];
                let hi = [Complex::new(<$t>::MAX, 0.0); 9];
                let v9 = (&x[..], &one[..]);
                bu_line(t, v9, &[1, 9], ok, (9, 9, s))?;
                bu_line(t, v9, &[0, 4, 9], ok, (8, 9, s))?;
                bu_line(t, (&x, &sd2), &[0, 4, 9], ok, (9, 9, s))?;
                bu_line(t, (&x, &neg), &[0, 4, 9], ok, (9, 9, s))?;
                bu_line(t, (&x, &nan), &[0, 4, 9], ok, (9, 9, s))?;
                bu_line(t, v9, &[0, 4, 9], ok, (9, 8, s))?;
                bu_line(t, v9, &[0, 4, 9], ok, (9, 9, 1))?;
                bu_line(t, (&bad, &one), &[0, 4, 9], ok, (9, 9, s))?;
                bu_line(t, (&hi, &one), &[0, 4, 9], ok, (9, 9, s))?;
                Ok(())
            }

            fn b_line(
                t: &mut String,
                x: &[Complex<$t>],
                offs: &[usize],
                (d, (mn, m)): (Direction, (&str, Norm)),
                (out_len, scratch_len): (usize, usize),
            ) -> core::fmt::Result {
                let mut out = vec![Complex::<$t>::ZERO; out_len];
                let mut scratch = vec![Complex::<$t>::ZERO; scratch_len];
                let value = match fft_batch(x, offs, d, m, &mut out, &mut scratch) {
                    Err(e) => format!("error:{e}"),
                    Ok(()) => cx(&out),
                };
                writeln!(
                    t,
                    "fft_batch{}\t{}\t{}\t{}\t{mn}\t{out_len}\t{scratch_len}\t{value}",
                    $suffix,
                    cx(x),
                    list(offs),
                    dir_name(d)
                )
            }

            fn bu_line(
                t: &mut String,
                (x, sd): (&[Complex<$t>], &[Complex<$t>]),
                offs: &[usize],
                (d, (mn, m)): (Direction, (&str, Norm)),
                (out_len, var_len, scratch_len): (usize, usize, usize),
            ) -> core::fmt::Result {
                let mut out = vec![Complex::<$t>::ZERO; out_len];
                let mut var = vec![ComplexVariance::<$t>::ZERO; var_len];
                let mut scratch = vec![Complex::<$t>::ZERO; scratch_len];
                let value = match fft_batch_u(x, sd, offs, d, m, &mut out, &mut var, &mut scratch) {
                    Err(e) => format!("error:{e}"),
                    Ok(()) => format!(
                        "{};{}",
                        cx(&out),
                        var.iter()
                            .flat_map(|v| [hx(v.re), hx(v.im), hx(v.covariance)])
                            .collect::<Vec<_>>()
                            .join(",")
                    ),
                };
                writeln!(
                    t,
                    "fft_batch_u{}\t{}\t{}\t{}\t{}\t{mn}\t{out_len}\t{var_len}\t{scratch_len}\t{value}",
                    $suffix,
                    cx(x),
                    cx(sd),
                    list(offs),
                    dir_name(d)
                )
            }

            fn line(
                t: &mut String,
                x: &[Complex<$t>],
                (shape, kinds): (&[usize], &[AxisKind]),
                (mn, m): (&str, Norm),
                (out_len, scratch_len): (usize, usize),
            ) -> core::fmt::Result {
                let mut out = vec![Complex::<$t>::ZERO; out_len];
                let mut scratch = vec![Complex::<$t>::ZERO; scratch_len];
                let value = match transform_axes(x, shape, kinds, m, &mut out, &mut scratch) {
                    Err(e) => format!("error:{e}"),
                    Ok(()) => cx(&out),
                };
                writeln!(
                    t,
                    "transform_axes{}\t{}\t{}\t{}\t{mn}\t{out_len}\t{scratch_len}\t{value}",
                    $suffix,
                    cx(x),
                    list(shape),
                    kinds_text(kinds)
                )
            }
        }
    };
}

precision!(f64_lines, f64, "16", "");
precision!(f32_lines, f32, "8", "_f32");

/// Appends the lines of this module.
pub(super) fn append(t: &mut String) -> core::fmt::Result {
    f64_lines::transforms(t)?;
    f32_lines::transforms(t)?;
    f64_lines::uncertain(t)?;
    f32_lines::uncertain(t)?;
    f64_lines::batches(t)?;
    f32_lines::batches(t)?;
    batch_lens(t)
}

/// The lines of `fft_batch_scratch_len`: the offsets and the length.
fn batch_lens(t: &mut String) -> core::fmt::Result {
    let cases: [&[usize]; 8] = [
        &[0, 2, 7],
        &[0, 0, 0],
        &[5, 2, 6],
        &[],
        &[3],
        &[0, 1],
        &[0, 8, 9],
        &[0, 4_294_967_295, 4_294_967_296],
    ];
    for offsets in cases {
        writeln!(
            t,
            "fft_batch_scratch_len\t{}\t{}",
            list(offsets),
            fft_batch_scratch_len(offsets)
        )?;
    }
    Ok(())
}
