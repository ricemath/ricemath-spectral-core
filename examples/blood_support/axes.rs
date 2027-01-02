//! Embedded replay inputs for the functions of `axes`. Results are always computed by the Rust library.
use core::fmt::Write as _;
use ricemath_spectral_core::{
    Complex, ComplexVariance, Direction, Norm, fftfreq, fftn, fftn_scratch_len, fftn_u, fftshift,
    ifftshift, rfftfreq,
};

const DIRECTIONS: [(Direction, &str); 2] = [
    (Direction::Forward, "forward"),
    (Direction::Inverse, "inverse"),
];
const NORMS: [(Norm, &str); 3] = [
    (Norm::Backward, "backward"),
    (Norm::Ortho, "ortho"),
    (Norm::Forward, "forward"),
];
/// Shapes with the axes that the cases transform.
const LAYOUTS: [(&[usize], &[usize]); 9] = [
    (&[2, 2], &[0, 1]),
    (&[3, 4], &[0]),
    (&[3, 4], &[1]),
    (&[3, 4], &[1, 0]),
    (&[2, 3, 2], &[0, 2]),
    (&[7], &[0]),
    (&[5, 2], &[0]),
    (&[4], &[]),
    (&[1, 6], &[0, 1]),
];

fn list(v: &[usize]) -> String {
    v.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",")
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

            fn signal(n: usize) -> Vec<Complex<$t>> {
                (0..n).map(|i| Complex::new(sample(i).0, sample(i).1)).collect()
            }

            fn with_nan(v: Vec<Complex<$t>>, at: usize) -> Vec<Complex<$t>> {
                v.into_iter()
                    .enumerate()
                    .map(|(i, c)| if i == at { Complex::new(<$t>::NAN, 0.0) } else { c })
                    .collect()
            }

            fn deviations(n: usize) -> Vec<Complex<$t>> {
                (0..n)
                    .map(|i| Complex::new(sample(i).0.abs() + 0.25, sample(i).1.abs()))
                    .collect()
            }

            pub(super) fn transforms(t: &mut String) -> core::fmt::Result {
                let f = Direction::Forward;
                let b = Norm::Backward;
                for (shape, axes) in LAYOUTS {
                    let n: usize = shape.iter().product();
                    for (d, dn) in DIRECTIONS {
                        for (m, mn) in NORMS {
                            let s = fftn_scratch_len(shape, axes);
                            line(t, &signal(n), (shape, axes), ((dn, d), (mn, m)), (n, s))?;
                        }
                    }
                }
                let x = signal(12);
                let bad = with_nan(signal(12), 3);
                let s = fftn_scratch_len(&[3, 4], &[0, 1]);
                let ok = (("forward", f), ("backward", b));
                line(t, &x, (&[3, 4], &[0, 0]), ok, (12, s))?;
                line(t, &x, (&[3, 4], &[2]), ok, (12, s))?;
                line(t, &x, (&[3, 0], &[0]), ok, (12, s))?;
                line(t, &x, (&[4_294_967_296], &[0]), ok, (0, 0))?;
                line(t, &[], (&[1 << 31, 1 << 31, 1 << 31], &[]), ok, (0, 0))?;
                line(t, x.get(..11).unwrap_or(&[]), (&[3, 4], &[0]), ok, (12, s))?;
                line(t, &x, (&[3, 4], &[0]), ok, (11, s))?;
                line(t, &x, (&[3, 4], &[0, 1]), ok, (12, 3))?;
                line(t, &bad, (&[3, 4], &[0]), ok, (12, s))?;
                line(t, &bad, (&[3, 4], &[0]), ok, (12, 0))?;
                if $suffix.is_empty() {
                    for (shape, axes) in [(&[3, 4][..], &[0, 1][..]), (&[4], &[0]), (&[3], &[5]), (&[], &[])] {
                        writeln!(t, "fftn_scratch_len\t{}\t{}\t{}", list(shape), list(axes), fftn_scratch_len(shape, axes))?;
                    }
                    writeln!(t, "fftn_scratch_len\t{}\t0\t{}", usize::MAX, fftn_scratch_len(&[usize::MAX], &[0]))?;
                }
                uncertain(t)
            }

            fn line(
                t: &mut String,
                x: &[Complex<$t>],
                (shape, axes): (&[usize], &[usize]),
                ((dn, d), (mn, m)): ((&str, Direction), (&str, Norm)),
                (out_len, scratch_len): (usize, usize),
            ) -> core::fmt::Result {
                let mut out = vec![Complex::<$t>::ZERO; out_len];
                let mut scratch = vec![Complex::<$t>::ZERO; scratch_len];
                let value = match fftn(x, shape, axes, d, m, &mut out, &mut scratch) {
                    Err(e) => format!("error:{e}"),
                    Ok(()) => cx(&out),
                };
                writeln!(
                    t,
                    "fftn{}\t{}\t{}\t{}\t{dn}\t{mn}\t{out_len}\t{scratch_len}\t{value}",
                    $suffix,
                    cx(x),
                    list(shape),
                    list(axes)
                )
            }

            fn uncertain(t: &mut String) -> core::fmt::Result {
                let f = Direction::Forward;
                for (shape, axes) in LAYOUTS {
                    let n: usize = shape.iter().product();
                    for (d, dn) in DIRECTIONS {
                        let s = fftn_scratch_len(shape, axes);
                        let one = [Complex::new(1.0, 0.5)];
                        let each = deviations(n);
                        for sd in [&one[..], &each[..]] {
                            uline(t, (&signal(n), sd), (shape, axes), ((dn, d), ("ortho", Norm::Ortho)), (n, n, s))?;
                        }
                    }
                }
                let x = signal(4);
                let sd = [Complex::new(1.0, 0.0)];
                let ok = ("forward", f);
                let bk = ("backward", Norm::Backward);
                let s = fftn_scratch_len(&[2, 2], &[0, 1]);
                uline(t, (&x, &sd), (&[2, 2], &[0, 1]), (ok, bk), (4, 4, s))?;
                uline(t, (&x, &sd), (&[2, 2], &[0, 0]), (ok, bk), (4, 4, s))?;
                uline(t, (&x, &[Complex::ZERO; 3]), (&[2, 2], &[0]), (ok, bk), (4, 4, s))?;
                uline(t, (&x, &[Complex::new(-1.0, 1.0)]), (&[2, 2], &[0]), (ok, bk), (4, 4, s))?;
                uline(t, (&x, &[Complex::new(1.0, <$t>::INFINITY)]), (&[2, 2], &[0]), (ok, bk), (4, 4, s))?;
                uline(t, (&x, &sd), (&[2, 2], &[0]), (ok, bk), (4, 3, s))?;
                uline(t, (&x, &sd), (&[2, 2], &[0]), (ok, bk), (3, 4, s))?;
                uline(t, (&x, &sd), (&[2, 2], &[0, 1]), (ok, bk), (4, 4, 2))?;
                let bad = with_nan(signal(4), 1);
                uline(t, (&bad, &sd), (&[2, 2], &[0]), (ok, bk), (4, 4, s))
            }

            fn uline(
                t: &mut String,
                (x, std_dev): (&[Complex<$t>], &[Complex<$t>]),
                (shape, axes): (&[usize], &[usize]),
                ((dn, d), (mn, m)): ((&str, Direction), (&str, Norm)),
                (out_len, var_len, scratch_len): (usize, usize, usize),
            ) -> core::fmt::Result {
                let mut out = vec![Complex::<$t>::ZERO; out_len];
                let mut var = vec![ComplexVariance::<$t>::ZERO; var_len];
                let mut scratch = vec![Complex::<$t>::ZERO; scratch_len];
                let r = fftn_u(x, std_dev, shape, axes, (d, m), &mut out, &mut var, &mut scratch);
                let value = match r {
                    Err(e) => format!("error:{e}"),
                    Ok(()) => format!("{};{}", cx(&out), vx(&var)),
                };
                writeln!(
                    t,
                    "fftn_u{}\t{}\t{}\t{}\t{}\t{dn}\t{mn}\t{out_len}\t{var_len}\t{scratch_len}\t{value}",
                    $suffix,
                    cx(x),
                    cx(std_dev),
                    list(shape),
                    list(axes)
                )
            }

            pub(super) fn frequencies(t: &mut String) -> core::fmt::Result {
                let cases: [($t, usize); 6] = [(1.0, 4), (1.0, 5), (0.5, 1), (2.0, 8), (0.1, 7), (-1.0, 3)];
                for (spacing, n) in cases {
                    let mut out = vec![0.0; n];
                    let value = match fftfreq(spacing, &mut out) {
                        Err(e) => format!("error:{e}"),
                        Ok(()) => fx(&out),
                    };
                    writeln!(t, "fftfreq{}\t{}\t{n}\t{value}", $suffix, hx(spacing))?;
                    let r = n / 2 + 1;
                    let mut out = vec![0.0; r];
                    let value = match rfftfreq(n, spacing, &mut out) {
                        Err(e) => format!("error:{e}"),
                        Ok(()) => fx(&out),
                    };
                    writeln!(t, "rfftfreq{}\t{n}\t{}\t{r}\t{value}", $suffix, hx(spacing))?;
                }
                let errors: [($t, usize); 3] = [(0.0, 4), (<$t>::NAN, 4), (<$t>::INFINITY, 2)];
                for (spacing, n) in errors {
                    let mut out = vec![0.0; n];
                    let value = fftfreq(spacing, &mut out).map_or_else(|e| format!("error:{e}"), |()| fx(&out));
                    writeln!(t, "fftfreq{}\t{}\t{n}\t{value}", $suffix, hx(spacing))?;
                    let value = rfftfreq(n, spacing, &mut out).map_or_else(|e| format!("error:{e}"), |()| fx(&out));
                    writeln!(t, "rfftfreq{}\t{n}\t{}\t{n}\t{value}", $suffix, hx(spacing))?;
                }
                for (name, n, len) in [("fftfreq", 0_usize, 0_usize), ("rfftfreq", 0, 1), ("rfftfreq", 4, 4)] {
                    let mut o: Vec<$t> = vec![0.0; len];
                    let r = if name == "fftfreq" { fftfreq(1.0, &mut o) } else { rfftfreq(n, 1.0, &mut o) };
                    let value = r.map_or_else(|e| format!("error:{e}"), |()| fx(&o));
                    if name == "fftfreq" {
                        writeln!(t, "fftfreq{}\t{}\t{len}\t{value}", $suffix, hx(1.0))?;
                    } else {
                        writeln!(t, "rfftfreq{}\t{n}\t{}\t{len}\t{value}", $suffix, hx(1.0))?;
                    }
                }
                shifts(t)
            }

            fn shift_line(t: &mut String, data: &[$t], shape: &[usize], axes: &[usize]) -> core::fmt::Result {
                for (name, inverse) in [("fftshift", false), ("ifftshift", true)] {
                    let mut x = data.to_vec();
                    let r = if inverse { ifftshift(&mut x, shape, axes) } else { fftshift(&mut x, shape, axes) };
                    let value = r.map_or_else(|e| format!("error:{e}"), |()| fx(&x));
                    writeln!(t, "{name}{}\t{}\t{}\t{}\t{value}", $suffix, fx(data), list(shape), list(axes))?;
                }
                Ok(())
            }

            fn shifts(t: &mut String) -> core::fmt::Result {
                let ramp = |n: usize| -> Vec<$t> { (0..n).map(|i| <$t>::from(u8::try_from(i).unwrap_or(0))).collect() };
                shift_line(t, &ramp(8), &[8], &[0])?;
                shift_line(t, &ramp(5), &[5], &[0])?;
                shift_line(t, &ramp(6), &[2, 3], &[1])?;
                shift_line(t, &ramp(6), &[2, 3], &[0, 1])?;
                shift_line(t, &ramp(6), &[2, 3], &[])?;
                shift_line(t, &ramp(4), &[3], &[0])?;
                shift_line(t, &ramp(4), &[4], &[1])?;
                shift_line(t, &ramp(4), &[4], &[0, 0])?;
                shift_line(t, &ramp(4), &[0], &[0])
            }
        }
    };
}

precision!(p64, f64, "16", "");
precision!(p32, f32, "8", "_f32");

pub(super) fn append(t: &mut String) -> core::fmt::Result {
    p64::transforms(t)?;
    p64::frequencies(t)?;
    p32::transforms(t)?;
    p32::frequencies(t)
}
