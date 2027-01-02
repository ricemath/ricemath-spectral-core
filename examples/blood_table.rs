//! Reference table for the Blood port: one line for each case, made by calling the library.
//!
//! A line has tab-separated fields: the function name, each input, and the result.
//! A float is its bits in hexadecimal (16 digits for f64, 8 for f32). A complex number is the
//! two floats with `,` between them, real part first. An integer is a decimal number.
//! The result of `Error.message` is the text of the `Display` form.

#[path = "blood_support/oracle.rs"]
mod oracle;

#[path = "blood_support/axes.rs"]
mod axes;

#[path = "blood_support/dft.rs"]
mod dft;

#[path = "blood_support/fourier.rs"]
mod fourier;

#[path = "blood_support/mixed.rs"]
mod mixed;

#[path = "blood_support/realn.rs"]
mod realn;

#[path = "blood_support/trig.rs"]
mod trig;

use core::error::Error as _;
use core::fmt::Write as _;
use ricemath_spectral_core::{Complex, ComplexVariance, Error};
use std::io::Write as _;

const F64_CASES: [f64; 8] = [1.0, 2.0, -4.5, 0.1, 0.0, -0.0, f64::MAX, f64::MIN_POSITIVE];

const F64_EDGE: [f64; 5] = [f64::INFINITY, f64::NEG_INFINITY, f64::NAN, 5e-324, 1e308];

const F32_CASES: [f32; 8] = [1.0, 2.0, -4.5, 0.1, 0.0, -0.0, f32::MAX, f32::MIN_POSITIVE];

const F32_EDGE: [f32; 5] = [f32::INFINITY, f32::NEG_INFINITY, f32::NAN, 1e-45, 3e38];

fn c64(c: Complex<f64>) -> String {
    format!("{:016x},{:016x}", c.re.to_bits(), c.im.to_bits())
}

fn c32(c: Complex<f32>) -> String {
    format!("{:08x},{:08x}", c.re.to_bits(), c.im.to_bits())
}

fn pairs64() -> Vec<(Complex<f64>, Complex<f64>)> {
    let mut v = Vec::new();
    let a = Complex::new(1.0, 2.0);
    v.push((a, Complex::new(3.0, -4.0)));
    v.push((Complex::new(0.0, 1.0), Complex::new(0.0, 1.0)));
    v.push((Complex::new(0.1, -0.2), Complex::new(0.3, 0.7)));
    v.push((Complex::new(-0.0, 0.0), Complex::new(0.0, -0.0)));
    v.push((Complex::new(f64::MAX, 1.0), Complex::new(2.0, 1.0)));
    v.push((Complex::new(f64::INFINITY, 1.0), Complex::new(0.0, 1.0)));
    v.push((Complex::new(f64::NAN, 1.0), Complex::new(1.0, 1.0)));
    v.push((Complex::new(5e-324, 1e308), Complex::new(1e308, 5e-324)));
    v
}

fn pairs32() -> Vec<(Complex<f32>, Complex<f32>)> {
    let v = vec![
        (Complex::new(1.0, 2.0), Complex::new(3.0, -4.0)),
        (Complex::new(0.0, 1.0), Complex::new(0.0, 1.0)),
        (Complex::new(0.1, -0.2), Complex::new(0.3, 0.7)),
        (Complex::new(-0.0, 0.0), Complex::new(0.0, -0.0)),
        (Complex::new(f32::MAX, 1.0), Complex::new(2.0, 1.0)),
        (Complex::new(f32::INFINITY, 1.0), Complex::new(0.0, 1.0)),
        (Complex::new(f32::NAN, 1.0), Complex::new(1.0, 1.0)),
        (Complex::new(1e-45, 3e38), Complex::new(3e38, 1e-45)),
    ];
    v
}

fn errors() -> Vec<(String, Error)> {
    let mut v = Vec::new();
    let cases = [
        Error::InvalidInput {
            name: "x",
            reason: "must be finite",
        },
        Error::InvalidInput {
            name: "scale",
            reason: "must be positive",
        },
        Error::InvalidInput {
            name: "n",
            reason: "",
        },
        Error::Length {
            name: "buf",
            expected: 8,
            found: 3,
        },
        Error::Length {
            name: "out",
            expected: 0,
            found: 18_446_744_073_709_551_615,
        },
        Error::Length {
            name: "scratch",
            expected: 1024,
            found: 0,
        },
        Error::Overflow { function: "f" },
        Error::Overflow {
            function: "fft_scratch_len",
        },
        Error::Overflow { function: "rfft" },
    ];
    for e in cases {
        let fields = match e {
            Error::InvalidInput { name, reason } => format!("InvalidInput\t{name}\t{reason}"),
            Error::Length {
                name,
                expected,
                found,
            } => {
                format!("Length\t{name}\t{expected}\t{found}")
            }
            Error::Overflow { function } => format!("Overflow\t{function}"),
            _ => String::new(),
        };
        v.push((fields, e));
    }
    v
}

fn main() -> Result<(), core::fmt::Error> {
    let mut t = String::new();
    writeln!(t, "Complex.zero\t{}", c64(Complex::ZERO))?;
    writeln!(t, "Complex_f32.zero\t{}", c32(Complex::ZERO))?;
    let z64 = ComplexVariance::<f64>::ZERO;
    writeln!(
        t,
        "ComplexVariance.zero\t{:016x},{:016x},{:016x}",
        z64.re.to_bits(),
        z64.im.to_bits(),
        z64.covariance.to_bits()
    )?;
    let z32 = ComplexVariance::<f32>::ZERO;
    writeln!(
        t,
        "ComplexVariance_f32.zero\t{:08x},{:08x},{:08x}",
        z32.re.to_bits(),
        z32.im.to_bits(),
        z32.covariance.to_bits()
    )?;
    let f64s: Vec<f64> = F64_CASES.iter().chain(&F64_EDGE).copied().collect();
    let f32s: Vec<f32> = F32_CASES.iter().chain(&F32_EDGE).copied().collect();
    for w in f64s.windows(2) {
        let &[x, y] = w else { continue };
        let c = Complex::new(x, y);
        writeln!(
            t,
            "Complex.new\t{:016x}\t{:016x}\t{}",
            x.to_bits(),
            y.to_bits(),
            c64(c)
        )?;
    }
    for w in f32s.windows(2) {
        let &[x, y] = w else { continue };
        let c = Complex::new(x, y);
        writeln!(
            t,
            "Complex_f32.new\t{:08x}\t{:08x}\t{}",
            x.to_bits(),
            y.to_bits(),
            c32(c)
        )?;
    }
    for (a, b) in pairs64() {
        writeln!(t, "Complex.add\t{}\t{}\t{}", c64(a), c64(b), c64(a + b))?;
        writeln!(t, "Complex.sub\t{}\t{}\t{}", c64(a), c64(b), c64(a - b))?;
        writeln!(t, "Complex.mul\t{}\t{}\t{}", c64(a), c64(b), c64(a * b))?;
    }
    for (a, b) in pairs32() {
        writeln!(t, "Complex_f32.add\t{}\t{}\t{}", c32(a), c32(b), c32(a + b))?;
        writeln!(t, "Complex_f32.sub\t{}\t{}\t{}", c32(a), c32(b), c32(a - b))?;
        writeln!(t, "Complex_f32.mul\t{}\t{}\t{}", c32(a), c32(b), c32(a * b))?;
    }
    for (fields, e) in errors() {
        // The error value has no source: the chain ends here.
        debug_assert!(e.source().is_none());
        writeln!(t, "Error.message\t{fields}\t{e}")?;
    }
    dft::append(&mut t)?;
    trig::append(&mut t)?;
    fourier::append(&mut t)?;
    axes::append(&mut t)?;
    mixed::append(&mut t)?;
    realn::append(&mut t)?;
    t.push_str(&String::from_utf8_lossy(&oracle::table()?));
    std::io::stdout()
        .lock()
        .write_all(t.as_bytes())
        .map_err(|_| core::fmt::Error)
}
