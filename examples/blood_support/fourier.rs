//! Embedded replay inputs for `fft` and `fft_scratch_len`. Results are always computed by the Rust library.
use core::fmt::Write as _;
use ricemath_spectral_core::{Complex, Direction, Norm, fft, fft_scratch_len};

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
    cases64(t)?;
    cases32(t)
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
