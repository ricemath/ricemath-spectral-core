//! Embedded replay inputs for the eight public functions of `fourier`. Results are always computed by the Rust library.
use core::fmt::Write as _;
use ricemath_spectral_core::{
    Complex, ComplexVariance, Direction, Norm, fft, fft_scratch_len, fft_u, irfft, irfft_u,
    next_fast_len, rfft, rfft_u,
};

pub(super) fn append(t: &mut String) -> core::fmt::Result {
    for n in [
        0_usize,
        1,
        2,
        3,
        7,
        8,
        13,
        1000,
        4_294_967_297,
        1 << 62,
        usize::MAX,
    ] {
        writeln!(t, "fft_scratch_len\t{n}\t{}", fft_scratch_len(n))?;
    }
    for n in [
        0_usize,
        1,
        2,
        7,
        13,
        1000,
        1025,
        1080,
        4_294_967_297,
        usize::MAX,
    ] {
        let value = match next_fast_len(n) {
            Ok(v) => v.to_string(),
            Err(e) => format!("error:{e}"),
        };
        writeln!(t, "next_fast_len\t{n}\t{value}")?;
    }
    cases64(t)?;
    cases32(t)?;
    measured64(t)?;
    measured32(t)?;
    real64(t)?;
    real32(t)
}

const DIRECTIONS: [(Direction, &str); 2] = [
    (Direction::Forward, "forward"),
    (Direction::Inverse, "inverse"),
];
const NORMS: [(Norm, &str); 3] = [
    (Norm::Backward, "backward"),
    (Norm::Ortho, "ortho"),
    (Norm::Forward, "forward"),
];
/// Lengths with factors 2, 3 and 5, and lengths that use Bluestein's method.
const LENGTHS: [usize; 11] = [1, 2, 3, 4, 5, 6, 8, 9, 12, 7, 11];

/// A sample `i` of a test signal.
fn sample(i: usize) -> (f64, f64) {
    let a = f64::from(u32::try_from((i * 7 + 3) % 11).unwrap_or(0)) * 0.25 - 1.0;
    let b = f64::from(u32::try_from((i * 5 + 1) % 7).unwrap_or(0)) * 0.5 - 1.0;
    (a, b)
}

/// Same values as `sample`, computed exactly in f32.
fn sample32(i: usize) -> (f32, f32) {
    let a = f32::from(u8::try_from((i * 7 + 3) % 11).unwrap_or(0)) * 0.25 - 1.0;
    let b = f32::from(u8::try_from((i * 5 + 1) % 7).unwrap_or(0)) * 0.5 - 1.0;
    (a, b)
}

fn signal64(n: usize) -> Vec<Complex<f64>> {
    (0..n)
        .map(|i| Complex::new(sample(i).0, sample(i).1))
        .collect()
}

fn signal32(n: usize) -> Vec<Complex<f32>> {
    (0..n)
        .map(|i| Complex::new(sample32(i).0, sample32(i).1))
        .collect()
}

fn list64(x: &[Complex<f64>]) -> String {
    x.iter()
        .flat_map(|v| {
            [
                format!("{:016x}", v.re.to_bits()),
                format!("{:016x}", v.im.to_bits()),
            ]
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn list32(x: &[Complex<f32>]) -> String {
    x.iter()
        .flat_map(|v| {
            [
                format!("{:08x}", v.re.to_bits()),
                format!("{:08x}", v.im.to_bits()),
            ]
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn cases64(t: &mut String) -> core::fmt::Result {
    for n in LENGTHS {
        let x = signal64(n);
        for (d, dn) in DIRECTIONS {
            for (m, mn) in NORMS {
                emit64(t, &x, (dn, d), (mn, m), n, fft_scratch_len(n))?;
            }
        }
    }
    let x = signal64(3);
    let big = vec![Complex::new(f64::MAX, 0.0); 2];
    let bad = [Complex::new(1.0, 0.0), Complex::new(f64::NAN, 0.0)];
    let inf = [Complex::new(f64::INFINITY, 0.0)];
    let f = Direction::Forward;
    emit64(t, &[], ("forward", f), ("backward", Norm::Backward), 0, 0)?;
    emit64(t, &x, ("forward", f), ("backward", Norm::Backward), 2, 6)?;
    emit64(t, &x, ("forward", f), ("backward", Norm::Backward), 3, 2)?;
    emit64(t, &bad, ("forward", f), ("backward", Norm::Backward), 2, 4)?;
    emit64(t, &inf, ("forward", f), ("backward", Norm::Backward), 1, 2)?;
    emit64(t, &big, ("forward", f), ("backward", Norm::Backward), 2, 4)?;
    // Errors are found in order: length of out before finite x before scratch.
    emit64(t, &bad, ("forward", f), ("backward", Norm::Backward), 1, 0)?;
    emit64(t, &bad, ("forward", f), ("backward", Norm::Backward), 2, 0)
}

fn emit64(
    t: &mut String,
    x: &[Complex<f64>],
    (dn, d): (&str, Direction),
    (mn, m): (&str, Norm),
    out_len: usize,
    scratch_len: usize,
) -> core::fmt::Result {
    let mut out = vec![Complex::ZERO; out_len];
    let mut scratch = vec![Complex::ZERO; scratch_len];
    let value = match fft(x, d, m, &mut out, &mut scratch) {
        Err(e) => format!("error:{e}"),
        Ok(()) => list64(&out),
    };
    writeln!(
        t,
        "fft\t{}\t{dn}\t{mn}\t{out_len}\t{scratch_len}\t{value}",
        list64(x)
    )
}

fn cases32(t: &mut String) -> core::fmt::Result {
    for n in LENGTHS {
        let x = signal32(n);
        for (d, dn) in DIRECTIONS {
            for (m, mn) in NORMS {
                emit32(t, &x, (dn, d), (mn, m), n, fft_scratch_len(n))?;
            }
        }
    }
    let x = signal32(3);
    let big = vec![Complex::new(f32::MAX, 0.0); 2];
    let bad = [Complex::new(1.0, 0.0), Complex::new(f32::NAN, 0.0)];
    let f = Direction::Forward;
    emit32(t, &[], ("forward", f), ("backward", Norm::Backward), 0, 0)?;
    emit32(t, &x, ("forward", f), ("backward", Norm::Backward), 2, 6)?;
    emit32(t, &x, ("forward", f), ("backward", Norm::Backward), 3, 2)?;
    emit32(t, &bad, ("forward", f), ("backward", Norm::Backward), 2, 4)?;
    emit32(t, &big, ("forward", f), ("backward", Norm::Backward), 2, 4)
}

fn emit32(
    t: &mut String,
    x: &[Complex<f32>],
    (dn, d): (&str, Direction),
    (mn, m): (&str, Norm),
    out_len: usize,
    scratch_len: usize,
) -> core::fmt::Result {
    let mut out = vec![Complex::ZERO; out_len];
    let mut scratch = vec![Complex::ZERO; scratch_len];
    let value = match fft(x, d, m, &mut out, &mut scratch) {
        Err(e) => format!("error:{e}"),
        Ok(()) => list32(&out),
    };
    writeln!(
        t,
        "fft_f32\t{}\t{dn}\t{mn}\t{out_len}\t{scratch_len}\t{value}",
        list32(x)
    )
}

/// The standard uncertainty of sample `i` of a test signal, exact in binary.
fn spread_of(i: usize) -> (f64, f64) {
    let a = f64::from(u32::try_from(i % 4).unwrap_or(0) + 1) * 0.25;
    let b = f64::from(u32::try_from((i + 1) % 3).unwrap_or(0)) * 0.5;
    (a, b)
}

fn sd64(n: usize) -> Vec<Complex<f64>> {
    (0..n)
        .map(|i| Complex::new(spread_of(i).0, spread_of(i).1))
        .collect()
}

fn sd32(n: usize) -> Vec<Complex<f32>> {
    (0..n)
        .map(|i| {
            let a = f32::from(u8::try_from(i % 4).unwrap_or(0) + 1) * 0.25;
            let b = f32::from(u8::try_from((i + 1) % 3).unwrap_or(0)) * 0.5;
            Complex::new(a, b)
        })
        .collect()
}

fn vlist64(v: &[ComplexVariance<f64>]) -> String {
    v.iter()
        .map(|z| {
            format!(
                "{:016x},{:016x},{:016x}",
                z.re.to_bits(),
                z.im.to_bits(),
                z.covariance.to_bits()
            )
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn vlist32(v: &[ComplexVariance<f32>]) -> String {
    v.iter()
        .map(|z| {
            format!(
                "{:08x},{:08x},{:08x}",
                z.re.to_bits(),
                z.im.to_bits(),
                z.covariance.to_bits()
            )
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// Lengths of the three output slices of a `fft_u` case: out, variance, scratch.
type Sizes = (usize, usize, usize);
type HalfCase<T> = (Vec<Complex<T>>, Vec<Complex<T>>, Sizes);

fn measured64(t: &mut String) -> core::fmt::Result {
    for n in LENGTHS {
        let x = signal64(n);
        let sd = sd64(n);
        for (d, dn) in DIRECTIONS {
            for (m, mn) in NORMS {
                emit_u64(t, (&x, &sd), (dn, d), (mn, m), (n, n, fft_scratch_len(n)))?;
            }
        }
    }
    let x = signal64(3);
    let sd = sd64(3);
    let two = sd64(2);
    let one = [Complex::new(0.75, 0.25)];
    let neg = [Complex::new(-1.0, 0.0); 3];
    let nan = [Complex::new(f64::NAN, 0.0); 3];
    let big = vec![Complex::new(f64::MAX, 0.0); 2];
    let bad = [Complex::new(1.0, 0.0), Complex::new(f64::NAN, 0.0)];
    let f = (Direction::Forward, "forward");
    let b = (Norm::Backward, "backward");
    let (fd, bn) = (("forward", f.0), ("backward", b.0));
    let _ = (f.1, b.1);
    emit_u64(t, (&x, &one), fd, bn, (3, 3, 6))?;
    emit_u64(t, (&[], &[]), fd, bn, (0, 0, 0))?;
    emit_u64(t, (&x, &two), fd, bn, (3, 3, 6))?;
    emit_u64(t, (&x, &neg), fd, bn, (3, 3, 6))?;
    emit_u64(t, (&x, &nan), fd, bn, (3, 3, 6))?;
    emit_u64(t, (&x, &sd), fd, bn, (3, 2, 6))?;
    emit_u64(t, (&x, &sd), fd, bn, (2, 3, 6))?;
    emit_u64(t, (&x, &sd), fd, bn, (3, 3, 2))?;
    emit_u64(t, (&bad, &two), fd, bn, (2, 2, 4))?;
    emit_u64(t, (&big, &two), fd, bn, (2, 2, 4))
}

fn emit_u64(
    t: &mut String,
    (x, sd): (&[Complex<f64>], &[Complex<f64>]),
    (dn, d): (&str, Direction),
    (mn, m): (&str, Norm),
    (out_len, var_len, scratch_len): Sizes,
) -> core::fmt::Result {
    let mut out = vec![Complex::ZERO; out_len];
    let mut variance = vec![ComplexVariance::ZERO; var_len];
    let mut scratch = vec![Complex::ZERO; scratch_len];
    let value = match fft_u(x, sd, d, m, &mut out, &mut variance, &mut scratch) {
        Err(e) => format!("error:{e}"),
        Ok(()) => format!("{};{}", list64(&out), vlist64(&variance)),
    };
    writeln!(
        t,
        "fft_u\t{}\t{}\t{dn}\t{mn}\t{out_len}\t{var_len}\t{scratch_len}\t{value}",
        list64(x),
        list64(sd)
    )
}

fn measured32(t: &mut String) -> core::fmt::Result {
    for n in LENGTHS {
        let x = signal32(n);
        let sd = sd32(n);
        for (d, dn) in DIRECTIONS {
            for (m, mn) in NORMS {
                emit_u32(t, (&x, &sd), (dn, d), (mn, m), (n, n, fft_scratch_len(n)))?;
            }
        }
    }
    let x = signal32(3);
    let sd = sd32(3);
    let two = sd32(2);
    let one = [Complex::new(0.75_f32, 0.25)];
    let neg = [Complex::new(-1.0_f32, 0.0); 3];
    let big = vec![Complex::new(f32::MAX, 0.0); 2];
    let bad = [Complex::new(1.0_f32, 0.0), Complex::new(f32::NAN, 0.0)];
    let fd = ("forward", Direction::Forward);
    let bn = ("backward", Norm::Backward);
    emit_u32(t, (&x, &one), fd, bn, (3, 3, 6))?;
    emit_u32(t, (&[], &[]), fd, bn, (0, 0, 0))?;
    emit_u32(t, (&x, &two), fd, bn, (3, 3, 6))?;
    emit_u32(t, (&x, &neg), fd, bn, (3, 3, 6))?;
    emit_u32(t, (&x, &sd), fd, bn, (3, 2, 6))?;
    emit_u32(t, (&x, &sd), fd, bn, (2, 3, 6))?;
    emit_u32(t, (&x, &sd), fd, bn, (3, 3, 2))?;
    emit_u32(t, (&bad, &two), fd, bn, (2, 2, 4))?;
    emit_u32(t, (&big, &two), fd, bn, (2, 2, 4))
}

fn emit_u32(
    t: &mut String,
    (x, sd): (&[Complex<f32>], &[Complex<f32>]),
    (dn, d): (&str, Direction),
    (mn, m): (&str, Norm),
    (out_len, var_len, scratch_len): Sizes,
) -> core::fmt::Result {
    let mut out = vec![Complex::ZERO; out_len];
    let mut variance = vec![ComplexVariance::ZERO; var_len];
    let mut scratch = vec![Complex::ZERO; scratch_len];
    let value = match fft_u(x, sd, d, m, &mut out, &mut variance, &mut scratch) {
        Err(e) => format!("error:{e}"),
        Ok(()) => format!("{};{}", list32(&out), vlist32(&variance)),
    };
    writeln!(
        t,
        "fft_u_f32\t{}\t{}\t{dn}\t{mn}\t{out_len}\t{var_len}\t{scratch_len}\t{value}",
        list32(x),
        list32(sd)
    )
}

fn rlist64(x: &[f64]) -> String {
    x.iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}

fn rsignal64(n: usize) -> Vec<f64> {
    signal64(n).iter().map(|c| c.re).collect()
}

fn rsd64(n: usize) -> Vec<f64> {
    sd64(n).iter().map(|c| c.re).collect()
}

fn real64(t: &mut String) -> core::fmt::Result {
    let norms = [
        ("backward", Norm::Backward),
        ("ortho", Norm::Ortho),
        ("forward", Norm::Forward),
    ];
    let bad = [1.0, f64::NAN];
    let big = [f64::MAX; 2];
    let x3 = rsignal64(3);
    // rfft: out length, scratch length.
    let mut cases: Vec<(Vec<f64>, usize, usize)> = Vec::new();
    for n in LENGTHS {
        cases.push((rsignal64(n), n / 2 + 1, fft_scratch_len(n)));
    }
    cases.push((Vec::new(), 1, 0));
    cases.push((x3.clone(), 3, 6));
    cases.push((x3.clone(), 2, 2));
    cases.push((bad.to_vec(), 2, 4));
    cases.push((bad.to_vec(), 2, 0));
    cases.push((big.to_vec(), 2, 4));
    for (x, out_len, scratch_len) in &cases {
        for (mn, m) in norms {
            let mut out = vec![Complex::ZERO; *out_len];
            let mut scratch = vec![Complex::ZERO; *scratch_len];
            let value = match rfft(x, m, &mut out, &mut scratch) {
                Err(e) => format!("error:{e}"),
                Ok(()) => list64(&out),
            };
            writeln!(
                t,
                "rfft\t{}\t{mn}\t{out_len}\t{scratch_len}\t{value}",
                rlist64(x)
            )?;
        }
    }
    // rfft_u: out, variance, scratch lengths.
    let sd_one = [0.5];
    let sd_neg = [-1.0];
    let mut measured: Vec<(Vec<f64>, Vec<f64>, Sizes)> = Vec::new();
    for n in LENGTHS {
        measured.push((
            rsignal64(n),
            rsd64(n),
            (n / 2 + 1, n / 2 + 1, fft_scratch_len(n)),
        ));
    }
    measured.push((x3.clone(), sd_one.to_vec(), (2, 2, 6)));
    measured.push((Vec::new(), Vec::new(), (1, 1, 0)));
    measured.push((x3.clone(), rsd64(2), (2, 2, 6)));
    measured.push((x3.clone(), sd_neg.to_vec(), (2, 2, 6)));
    measured.push((x3.clone(), rsd64(3), (2, 1, 6)));
    measured.push((x3.clone(), rsd64(3), (1, 2, 6)));
    measured.push((x3.clone(), rsd64(3), (2, 2, 2)));
    measured.push((bad.to_vec(), rsd64(2), (2, 2, 4)));
    measured.push((big.to_vec(), rsd64(2), (2, 2, 4)));
    for (x, sd, (out_len, var_len, scratch_len)) in &measured {
        for (mn, m) in norms {
            let mut out = vec![Complex::ZERO; *out_len];
            let mut variance = vec![ComplexVariance::ZERO; *var_len];
            let mut scratch = vec![Complex::ZERO; *scratch_len];
            let value = match rfft_u(x, sd, m, &mut out, &mut variance, &mut scratch) {
                Err(e) => format!("error:{e}"),
                Ok(()) => format!("{};{}", list64(&out), vlist64(&variance)),
            };
            writeln!(
                t,
                "rfft_u\t{}\t{}\t{mn}\t{out_len}\t{var_len}\t{scratch_len}\t{value}",
                rlist64(x),
                rlist64(sd)
            )?;
        }
    }
    inverse64(t)
}

fn inverse64(t: &mut String) -> core::fmt::Result {
    let norms = [
        ("backward", Norm::Backward),
        ("ortho", Norm::Ortho),
        ("forward", Norm::Forward),
    ];
    // irfft: x is the half spectrum of the length that out has.
    let half = |n: usize| -> Vec<Complex<f64>> { signal64(n / 2 + 1) };
    let mut inverse: Vec<(Vec<Complex<f64>>, usize, usize)> = Vec::new();
    for n in LENGTHS {
        inverse.push((half(n), n, fft_scratch_len(n)));
    }
    inverse.push((half(4), 0, 0));
    inverse.push((half(4), 3, 6));
    inverse.push((half(3), 3, 2));
    inverse.push((
        vec![Complex::new(1.0, 0.0), Complex::new(f64::NAN, 0.0)],
        2,
        4,
    ));
    inverse.push((
        vec![Complex::new(f64::MAX, 0.0), Complex::new(f64::MAX, 0.0)],
        2,
        4,
    ));
    for (x, out_len, scratch_len) in &inverse {
        for (mn, m) in norms {
            let mut out = vec![0.0; *out_len];
            let mut scratch = vec![Complex::ZERO; *scratch_len];
            let value = match irfft(x, m, &mut out, &mut scratch) {
                Err(e) => format!("error:{e}"),
                Ok(()) => rlist64(&out),
            };
            writeln!(
                t,
                "irfft\t{}\t{mn}\t{out_len}\t{scratch_len}\t{value}",
                list64(x)
            )?;
        }
    }
    // irfft_u: out, out_std_dev, scratch lengths.
    let sdh = |n: usize| -> Vec<Complex<f64>> { sd64(n / 2 + 1) };
    let mut inverse_u: Vec<HalfCase<f64>> = Vec::new();
    for n in LENGTHS {
        inverse_u.push((half(n), sdh(n), (n, n, fft_scratch_len(n))));
    }
    inverse_u.push((half(4), vec![Complex::new(0.5, 0.25)], (4, 4, 10)));
    inverse_u.push((half(4), sdh(4), (0, 0, 0)));
    inverse_u.push((half(4), sdh(2), (4, 4, 10)));
    inverse_u.push((half(4), vec![Complex::new(-1.0, 0.0)], (4, 4, 10)));
    inverse_u.push((half(4), sdh(4), (4, 3, 10)));
    inverse_u.push((half(3), sdh(4), (4, 4, 10)));
    inverse_u.push((half(4), sdh(4), (4, 4, 2)));
    inverse_u.push((
        vec![Complex::new(1.0, 0.0), Complex::new(f64::NAN, 0.0)],
        sdh(2),
        (2, 2, 4),
    ));
    inverse_u.push((vec![Complex::new(f64::MAX, 0.0); 2], sdh(2), (2, 2, 4)));
    for (x, sd, (out_len, sd_len, scratch_len)) in &inverse_u {
        for (mn, m) in norms {
            let mut out = vec![0.0; *out_len];
            let mut out_sd = vec![0.0; *sd_len];
            let mut scratch = vec![Complex::ZERO; *scratch_len];
            let value = match irfft_u(x, sd, m, &mut out, &mut out_sd, &mut scratch) {
                Err(e) => format!("error:{e}"),
                Ok(()) => format!("{};{}", rlist64(&out), rlist64(&out_sd)),
            };
            writeln!(
                t,
                "irfft_u\t{}\t{}\t{mn}\t{out_len}\t{sd_len}\t{scratch_len}\t{value}",
                list64(x),
                list64(sd)
            )?;
        }
    }
    Ok(())
}

fn rlist32(x: &[f32]) -> String {
    x.iter()
        .map(|v| format!("{:08x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}

fn rsignal32(n: usize) -> Vec<f32> {
    signal32(n).iter().map(|c| c.re).collect()
}

fn rsd32(n: usize) -> Vec<f32> {
    sd32(n).iter().map(|c| c.re).collect()
}

fn real32(t: &mut String) -> core::fmt::Result {
    let norms = [
        ("backward", Norm::Backward),
        ("ortho", Norm::Ortho),
        ("forward", Norm::Forward),
    ];
    let bad = [1.0, f32::NAN];
    let big = [f32::MAX; 2];
    let x3 = rsignal32(3);
    // rfft: out length, scratch length.
    let mut cases: Vec<(Vec<f32>, usize, usize)> = Vec::new();
    for n in LENGTHS {
        cases.push((rsignal32(n), n / 2 + 1, fft_scratch_len(n)));
    }
    cases.push((Vec::new(), 1, 0));
    cases.push((x3.clone(), 3, 6));
    cases.push((x3.clone(), 2, 2));
    cases.push((bad.to_vec(), 2, 4));
    cases.push((bad.to_vec(), 2, 0));
    cases.push((big.to_vec(), 2, 4));
    for (x, out_len, scratch_len) in &cases {
        for (mn, m) in norms {
            let mut out = vec![Complex::ZERO; *out_len];
            let mut scratch = vec![Complex::ZERO; *scratch_len];
            let value = match rfft(x, m, &mut out, &mut scratch) {
                Err(e) => format!("error:{e}"),
                Ok(()) => list32(&out),
            };
            writeln!(
                t,
                "rfft_f32\t{}\t{mn}\t{out_len}\t{scratch_len}\t{value}",
                rlist32(x)
            )?;
        }
    }
    // rfft_u: out, variance, scratch lengths.
    let sd_one = [0.5];
    let sd_neg = [-1.0];
    let mut measured: Vec<(Vec<f32>, Vec<f32>, Sizes)> = Vec::new();
    for n in LENGTHS {
        measured.push((
            rsignal32(n),
            rsd32(n),
            (n / 2 + 1, n / 2 + 1, fft_scratch_len(n)),
        ));
    }
    measured.push((x3.clone(), sd_one.to_vec(), (2, 2, 6)));
    measured.push((Vec::new(), Vec::new(), (1, 1, 0)));
    measured.push((x3.clone(), rsd32(2), (2, 2, 6)));
    measured.push((x3.clone(), sd_neg.to_vec(), (2, 2, 6)));
    measured.push((x3.clone(), rsd32(3), (2, 1, 6)));
    measured.push((x3.clone(), rsd32(3), (1, 2, 6)));
    measured.push((x3.clone(), rsd32(3), (2, 2, 2)));
    measured.push((bad.to_vec(), rsd32(2), (2, 2, 4)));
    measured.push((big.to_vec(), rsd32(2), (2, 2, 4)));
    for (x, sd, (out_len, var_len, scratch_len)) in &measured {
        for (mn, m) in norms {
            let mut out = vec![Complex::ZERO; *out_len];
            let mut variance = vec![ComplexVariance::ZERO; *var_len];
            let mut scratch = vec![Complex::ZERO; *scratch_len];
            let value = match rfft_u(x, sd, m, &mut out, &mut variance, &mut scratch) {
                Err(e) => format!("error:{e}"),
                Ok(()) => format!("{};{}", list32(&out), vlist32(&variance)),
            };
            writeln!(
                t,
                "rfft_u_f32\t{}\t{}\t{mn}\t{out_len}\t{var_len}\t{scratch_len}\t{value}",
                rlist32(x),
                rlist32(sd)
            )?;
        }
    }
    inverse32(t)
}

fn inverse32(t: &mut String) -> core::fmt::Result {
    let norms = [
        ("backward", Norm::Backward),
        ("ortho", Norm::Ortho),
        ("forward", Norm::Forward),
    ];
    // irfft: x is the half spectrum of the length that out has.
    let half = |n: usize| -> Vec<Complex<f32>> { signal32(n / 2 + 1) };
    let mut inverse: Vec<(Vec<Complex<f32>>, usize, usize)> = Vec::new();
    for n in LENGTHS {
        inverse.push((half(n), n, fft_scratch_len(n)));
    }
    inverse.push((half(4), 0, 0));
    inverse.push((half(4), 3, 6));
    inverse.push((half(3), 3, 2));
    inverse.push((
        vec![Complex::new(1.0, 0.0), Complex::new(f32::NAN, 0.0)],
        2,
        4,
    ));
    inverse.push((
        vec![Complex::new(f32::MAX, 0.0), Complex::new(f32::MAX, 0.0)],
        2,
        4,
    ));
    for (x, out_len, scratch_len) in &inverse {
        for (mn, m) in norms {
            let mut out = vec![0.0; *out_len];
            let mut scratch = vec![Complex::ZERO; *scratch_len];
            let value = match irfft(x, m, &mut out, &mut scratch) {
                Err(e) => format!("error:{e}"),
                Ok(()) => rlist32(&out),
            };
            writeln!(
                t,
                "irfft_f32\t{}\t{mn}\t{out_len}\t{scratch_len}\t{value}",
                list32(x)
            )?;
        }
    }
    // irfft_u: out, out_std_dev, scratch lengths.
    let sdh = |n: usize| -> Vec<Complex<f32>> { sd32(n / 2 + 1) };
    let mut inverse_u: Vec<HalfCase<f32>> = Vec::new();
    for n in LENGTHS {
        inverse_u.push((half(n), sdh(n), (n, n, fft_scratch_len(n))));
    }
    inverse_u.push((half(4), vec![Complex::new(0.5, 0.25)], (4, 4, 10)));
    inverse_u.push((half(4), sdh(4), (0, 0, 0)));
    inverse_u.push((half(4), sdh(2), (4, 4, 10)));
    inverse_u.push((half(4), vec![Complex::new(-1.0, 0.0)], (4, 4, 10)));
    inverse_u.push((half(4), sdh(4), (4, 3, 10)));
    inverse_u.push((half(3), sdh(4), (4, 4, 10)));
    inverse_u.push((half(4), sdh(4), (4, 4, 2)));
    inverse_u.push((
        vec![Complex::new(1.0, 0.0), Complex::new(f32::NAN, 0.0)],
        sdh(2),
        (2, 2, 4),
    ));
    inverse_u.push((vec![Complex::new(f32::MAX, 0.0); 2], sdh(2), (2, 2, 4)));
    for (x, sd, (out_len, sd_len, scratch_len)) in &inverse_u {
        for (mn, m) in norms {
            let mut out = vec![0.0; *out_len];
            let mut out_sd = vec![0.0; *sd_len];
            let mut scratch = vec![Complex::ZERO; *scratch_len];
            let value = match irfft_u(x, sd, m, &mut out, &mut out_sd, &mut scratch) {
                Err(e) => format!("error:{e}"),
                Ok(()) => format!("{};{}", rlist32(&out), rlist32(&out_sd)),
            };
            writeln!(
                t,
                "irfft_u_f32\t{}\t{}\t{mn}\t{out_len}\t{sd_len}\t{scratch_len}\t{value}",
                list32(x),
                list32(sd)
            )?;
        }
    }
    Ok(())
}
