//! Prints the result of the Rust core for every row of `tests/fixtures/values.tsv`.
//!
//! Run from the repository root:
//! `cargo run --offline --locked --quiet -p ricemath-spectral-core-wasm --example fixture_results`
//!
//! The program has no random numbers, no time and no paths. Two runs give the same text.
//!
//! # Line format
//!
//! Fields are separated by tabs. Each fixture row gives one line with eight fields:
//!
//! `R`, type, function number, `name:case`, arguments, results, status, detail.
//!
//! - type: `f64` for a function with floating-point results, `f32` for the same in single
//!   precision, `text` for a function with text or integers only.
//! - function number: the position of the function name in the sorted list of the function names
//!   of the fixture file, from 0.
//! - `name:case`: the function name, a colon and the case. The fixture file has no case names,
//!   so the case is the line number of the row in the fixture file (the first line is 1).
//! - arguments and results: lists separated by commas. A floating-point number is its bits as 16
//!   (`f64`) or 8 (`f32`) hexadecimal digits. An integer is `i` and its decimal digits. A text is
//!   `t` and its UTF-8 bytes as hexadecimal digits. A complex number is two numbers (real part,
//!   then imaginary part). A slice argument is `n` and its length, then its elements. An empty
//!   list is `-`.
//! - status: the C status number, 0 for success.
//! - detail: the name of the detail field that the C function sets, or `-`.
//!
//! The last line is `END` and a tab and the number of `R` lines.
//!
//! A result of the uncertainty function `dft_u` is the list of variances (real, imaginary and
//! covariance of each output). For the inverse direction the numbers are multiplied by the
//! square of the length, as the fixture rows have no factor.
//!
//! The program checks each result against the fixture value at the tolerance of the Rust tests
//! for that row. It ends with a failure status when one result does not agree.

use core::fmt::Write as _;
use std::io::Write as _;
use std::process::ExitCode;

use ricemath_spectral_core::{
    AxisKind, Complex, ComplexVariance, Direction, Error, Norm, RealKind, fft, fft_scratch_len,
    fft_u, fftfreq, fftn, fftn_scratch_len, next_fast_len, polar, real_scratch_len, real_transform,
    rfft, rfftfreq, transform_axes, transform_axes_scratch_len,
};

/// The fixture file.
const FIXTURES: &str = include_str!("../../tests/fixtures/values.tsv");

/// Rows that no public Rust function can run: exact `name:case`, then the reason. A row in this
/// list gives no `R` line. It is empty: every row has a public function.
pub(crate) const EXCEPTIONS: [(&str, &str); 0] = [];

/// One row of the fixture file.
struct Row {
    /// The function name.
    name: &'static str,
    /// The line number in the fixture file, from 1.
    line: usize,
    /// The arguments.
    args: Vec<&'static str>,
    /// The expected value.
    value: &'static str,
    /// The size for the error limit, or empty.
    scale: &'static str,
}

/// What a call gave.
enum Got {
    /// Floating-point numbers.
    Floats(Vec<f64>),
    /// One integer.
    Int(usize),
}

/// The tolerance: `abs + rel * |expected|`.
struct Tol {
    /// The absolute part.
    abs: f64,
    /// The relative part.
    rel: f64,
}

/// One computed row.
struct Case {
    /// The argument items.
    args: Vec<String>,
    /// The result, or the error of the library.
    got: Result<Got, Error>,
    /// The tolerance of the Rust test for this row.
    tol: Tol,
}

/// The text and the disagreements of one run.
#[derive(Debug)]
pub(crate) struct Rendered {
    /// The whole output.
    pub(crate) text: String,
    /// One message for each result that does not agree with its fixture value.
    pub(crate) mismatches: Vec<String>,
}

/// A float as its bits in 16 hexadecimal digits.
fn bits(v: f64) -> String {
    format!("{:016x}", v.to_bits())
}

/// An integer item.
fn int(v: usize) -> String {
    format!("i{v}")
}

/// A text item.
fn text(s: &str) -> String {
    let mut out = String::from("t");
    for b in s.bytes() {
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// A list: items with commas, or `-` when empty.
fn join(items: &[String]) -> String {
    if items.is_empty() {
        "-".to_owned()
    } else {
        items.join(",")
    }
}

/// A slice item: `n`, its length and its elements.
fn slice(len: usize, items: Vec<String>) -> String {
    let mut all = vec![format!("n{len}")];
    all.extend(items);
    all.join(",")
}

/// A slice of floats.
fn float_slice(v: &[f64]) -> String {
    slice(v.len(), v.iter().map(|x| bits(*x)).collect())
}

/// A slice of complex numbers; `v` has the real and imaginary parts one after the other.
fn complex_slice(v: &[f64]) -> String {
    slice(v.len() / 2, v.iter().map(|x| bits(*x)).collect())
}

/// A slice of integers.
fn int_slice(v: &[usize]) -> String {
    slice(v.len(), v.iter().map(|x| int(*x)).collect())
}

/// A slice of texts.
fn text_slice(v: &[&str]) -> String {
    slice(v.len(), v.iter().map(|x| text(x)).collect())
}

/// The floats of a list with commas.
fn floats(s: &str) -> Result<Vec<f64>, String> {
    let items = s.split(',').filter(|t| !t.is_empty());
    items
        .map(|t| t.parse::<f64>().map_err(|e| format!("number {t}: {e}")))
        .collect()
}

/// The integers of a list with commas.
fn sizes(s: &str) -> Result<Vec<usize>, String> {
    let items = s.split(',').filter(|t| !t.is_empty());
    items
        .map(|t| t.parse::<usize>().map_err(|e| format!("integer {t}: {e}")))
        .collect()
}

/// Complex numbers from the real and imaginary parts one after the other.
fn complex(v: &[f64]) -> Result<Vec<Complex<f64>>, String> {
    if v.len() % 2 != 0 {
        return Err("odd count of numbers for complex values".to_owned());
    }
    Ok(v.chunks_exact(2)
        .filter_map(|p| match p {
            [re, im] => Some(Complex::new(*re, *im)),
            _ => None,
        })
        .collect())
}

/// The real and imaginary parts of complex numbers one after the other.
fn flat(v: &[Complex<f64>]) -> Vec<f64> {
    v.iter().flat_map(|c| [c.re, c.im]).collect()
}

/// The argument `k` of a row.
fn arg(row: &Row, k: usize) -> Result<&'static str, String> {
    row.args
        .get(k)
        .copied()
        .ok_or_else(|| format!("{}:{}: no argument {k}", row.name, row.line))
}

/// The number `factor * epsilon * scale` as a tolerance.
fn scaled(row: &Row, factor: f64) -> Result<Tol, String> {
    let scale: f64 = row
        .scale
        .parse()
        .map_err(|e| format!("{}:{}: scale: {e}", row.name, row.line))?;
    Ok(Tol {
        abs: factor * f64::EPSILON * scale,
        rel: 0.0,
    })
}

/// The direction of a fixture name.
fn direction(name: &str) -> Direction {
    if name == "forward" {
        Direction::Forward
    } else {
        Direction::Inverse
    }
}

/// The normalisation of a fixture name.
fn norm_of(name: &str) -> Result<Norm, String> {
    match name {
        "backward" => Ok(Norm::Backward),
        "ortho" => Ok(Norm::Ortho),
        "forward" => Ok(Norm::Forward),
        other => Err(format!("norm {other}")),
    }
}

/// The kind of a real transform.
fn real_kind(name: &str) -> Result<RealKind, String> {
    match name {
        "dct1" => Ok(RealKind::Dct1),
        "dct2" => Ok(RealKind::Dct2),
        "dct3" => Ok(RealKind::Dct3),
        "dct4" => Ok(RealKind::Dct4),
        "dst1" => Ok(RealKind::Dst1),
        "dst2" => Ok(RealKind::Dst2),
        "dst3" => Ok(RealKind::Dst3),
        "dst4" => Ok(RealKind::Dst4),
        other => Err(format!("kind {other}")),
    }
}

/// The kind of one axis of a mixed transform.
fn axis_kind(name: &str) -> Result<AxisKind, String> {
    match name {
        "none" => Ok(AxisKind::None),
        "fft" => Ok(AxisKind::Fourier(Direction::Forward)),
        other => real_kind(other).map(AxisKind::Real),
    }
}

/// A case with floating-point results.
fn case(args: Vec<String>, got: Result<Vec<f64>, Error>, tol: Tol) -> Case {
    Case {
        args,
        got: got.map(Got::Floats),
        tol,
    }
}

/// The complex Fourier transform.
fn run_dft(row: &Row) -> Result<Case, String> {
    let (way, norm) = (arg(row, 0)?, arg(row, 1)?);
    let v = floats(arg(row, 2)?)?;
    let x = complex(&v)?;
    let mut out = vec![Complex::ZERO; x.len()];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(x.len())];
    let done = fft(&x, direction(way), norm_of(norm)?, &mut out, &mut scratch);
    let args = vec![text(way), text(norm), complex_slice(&v)];
    Ok(case(args, done.map(|()| flat(&out)), scaled(row, 16.0)?))
}

/// The output variances of the Fourier transform.
fn run_dft_u(row: &Row) -> Result<Case, String> {
    let way = arg(row, 0)?;
    let v = floats(arg(row, 1)?)?;
    let std_dev = complex(&v)?;
    let n = std_dev.len();
    let x = vec![Complex::new(1.0, 0.0); n];
    let (mut out, mut var) = (vec![Complex::ZERO; n], vec![ComplexVariance::ZERO; n]);
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(n)];
    let norm = Norm::Backward;
    let done = fft_u(
        &x,
        &std_dev,
        direction(way),
        norm,
        &mut out,
        &mut var,
        &mut scratch,
    );
    let factor = f64::from(u32::try_from(n).map_err(|e| e.to_string())?);
    let back = if direction(way) == Direction::Inverse {
        factor * factor
    } else {
        1.0
    };
    let got = done.map(|()| {
        let parts = var.iter().flat_map(|c| [c.re, c.im, c.covariance]);
        parts.map(|p| p * back).collect()
    });
    let args = vec![text(way), complex_slice(&v)];
    Ok(case(args, got, scaled(row, 32.0)?))
}

/// The Fourier transform of a real signal.
fn run_rfft(row: &Row) -> Result<Case, String> {
    let v = floats(arg(row, 0)?)?;
    let mut out = vec![Complex::ZERO; v.len() / 2 + 1];
    let mut scratch = vec![Complex::ZERO; fft_scratch_len(v.len())];
    let done = rfft(&v, Norm::Backward, &mut out, &mut scratch);
    let args = vec![float_slice(&v)];
    Ok(case(args, done.map(|()| flat(&out)), scaled(row, 16.0)?))
}

/// The cosine and sine transforms.
fn run_real(row: &Row) -> Result<Case, String> {
    let name = arg(row, 0)?;
    let kind = real_kind(name)?;
    let v = floats(arg(row, 1)?)?;
    let mut out = vec![0.0; v.len()];
    let mut scratch = vec![Complex::ZERO; real_scratch_len(v.len(), kind)];
    let done = real_transform(&v, kind, Norm::Backward, &mut out, &mut scratch);
    let args = vec![text(name), float_slice(&v)];
    Ok(case(args, done.map(|()| out), scaled(row, 48.0)?))
}

/// The transform along some axes.
fn run_fftn(row: &Row) -> Result<Case, String> {
    let shape = sizes(arg(row, 0)?)?;
    let axes = sizes(arg(row, 1)?)?;
    let v = floats(arg(row, 2)?)?;
    let x = complex(&v)?;
    let mut out = vec![Complex::ZERO; x.len()];
    let mut scratch = vec![Complex::ZERO; fftn_scratch_len(&shape, &axes)];
    let (way, norm) = (Direction::Forward, Norm::Backward);
    let done = fftn(&x, &shape, &axes, way, norm, &mut out, &mut scratch);
    let args = vec![int_slice(&shape), int_slice(&axes), complex_slice(&v)];
    Ok(case(args, done.map(|()| flat(&out)), scaled(row, 16.0)?))
}

/// A different transform on each axis.
fn run_mixed(row: &Row) -> Result<Case, String> {
    let shape = sizes(arg(row, 0)?)?;
    let names: Vec<&str> = arg(row, 1)?.split(',').collect();
    let kinds = names
        .iter()
        .map(|n| axis_kind(n))
        .collect::<Result<Vec<_>, _>>()?;
    let v = floats(arg(row, 2)?)?;
    let x = complex(&v)?;
    let mut out = vec![Complex::ZERO; x.len()];
    let mut scratch = vec![Complex::ZERO; transform_axes_scratch_len(&shape, &kinds)];
    let done = transform_axes(&x, &shape, &kinds, Norm::Backward, &mut out, &mut scratch);
    let args = vec![int_slice(&shape), text_slice(&names), complex_slice(&v)];
    Ok(case(args, done.map(|()| flat(&out)), scaled(row, 16.0)?))
}

/// The frequency lists.
fn run_freq(row: &Row, real: bool) -> Result<Case, String> {
    let n: usize = arg(row, 0)?.parse().map_err(|e| format!("n: {e}"))?;
    let spacing: f64 = arg(row, 1)?.parse().map_err(|e| format!("spacing: {e}"))?;
    let expected = floats(row.value)?;
    let mut out = vec![0.0; expected.len()];
    let done = if real {
        rfftfreq(n, spacing, &mut out)
    } else {
        fftfreq(spacing, &mut out)
    };
    let big = expected.iter().fold(1.0_f64, |a, b| a.max(b.abs()));
    let tol = Tol {
        abs: 4.0 * f64::EPSILON * big,
        rel: 0.0,
    };
    let args = vec![int(n), bits(spacing)];
    Ok(case(args, done.map(|()| out), tol))
}

/// The next fast length.
fn run_next_fast_len(row: &Row) -> Result<Case, String> {
    let n: usize = arg(row, 0)?.parse().map_err(|e| format!("n: {e}"))?;
    Ok(Case {
        args: vec![int(n)],
        got: next_fast_len(n).map(Got::Int),
        tol: Tol { abs: 0.0, rel: 0.0 },
    })
}

/// The amplitude and the phase.
fn run_polar(row: &Row) -> Result<Case, String> {
    let v = row
        .args
        .iter()
        .map(|a| a.parse::<f64>().map_err(|e| e.to_string()));
    let v = v.collect::<Result<Vec<f64>, String>>()?;
    let [re, im, vr, vi, cov] = *v.as_slice() else {
        return Err(format!(
            "{}:{}: polar needs 5 arguments",
            row.name, row.line
        ));
    };
    let variance = ComplexVariance {
        re: vr,
        im: vi,
        covariance: cov,
    };
    let got = polar(Complex::new(re, im), variance);
    let got = got.map(|p| vec![p.amplitude, p.amplitude_std_dev, p.phase, p.phase_std_dev]);
    let args = v.iter().map(|x| bits(*x)).collect();
    Ok(case(
        args,
        got,
        Tol {
            abs: 1e-14,
            rel: 1e-14,
        },
    ))
}

/// Runs one row.
fn run(row: &Row) -> Result<Case, String> {
    match row.name {
        "dft" => run_dft(row),
        "dft_u" => run_dft_u(row),
        "rfft" => run_rfft(row),
        "real_transform" => run_real(row),
        "fftn" => run_fftn(row),
        "mixed" => run_mixed(row),
        "fftfreq" => run_freq(row, false),
        "rfftfreq" => run_freq(row, true),
        "next_fast_len" => run_next_fast_len(row),
        "polar" => run_polar(row),
        other => Err(format!("{other}:{}: no public function", row.line)),
    }
}

/// The rows of the fixture file.
fn rows() -> Vec<Row> {
    let lines = FIXTURES.lines().enumerate().skip(2);
    let split = |(i, line): (usize, &'static str)| {
        let mut c = line.split('\t');
        Some(Row {
            name: c.next()?,
            line: i + 1,
            args: c.next()?.split(';').collect(),
            value: {
                c.next()?;
                c.next()?
            },
            scale: c.next()?,
        })
    };
    lines.filter_map(split).collect()
}

/// The status and the detail field of an error, as the C function gives them.
fn status(error: &Error) -> (u8, &'static str) {
    match error {
        Error::InvalidInput { name, .. } => (1, name),
        Error::Length { name, .. } => (2, name),
        Error::Overflow { function } => (3, function),
        _ => (5, "reason"),
    }
}

/// The results of a call as items, and whether they agree with the fixture value.
fn compare(row: &Row, got: &Got, tol: &Tol) -> Result<(Vec<String>, bool), String> {
    match got {
        Got::Int(n) => Ok((vec![int(*n)], n.to_string() == row.value)),
        Got::Floats(v) => {
            let expected = floats(row.value)?;
            let same = |(g, e): (&f64, &f64)| (g - e).abs() <= tol.abs + tol.rel * e.abs();
            let agree = v.len() == expected.len() && v.iter().zip(&expected).all(same);
            Ok((v.iter().map(|x| bits(*x)).collect(), agree))
        }
    }
}

/// The type field of a row.
fn kind_of(name: &str) -> &'static str {
    if name == "next_fast_len" {
        "text"
    } else {
        "f64"
    }
}

/// Makes the whole output text.
///
/// # Errors
///
/// A fixture row that this program cannot read.
pub(crate) fn render() -> Result<Rendered, String> {
    let all = rows();
    let mut names: Vec<&str> = all.iter().map(|r| r.name).collect();
    names.sort_unstable();
    names.dedup();
    let mut text = String::new();
    let mut mismatches = Vec::new();
    let mut count = 0_usize;
    for row in &all {
        let label = format!("{}:{}", row.name, row.line);
        if EXCEPTIONS.iter().any(|(name, _)| *name == label) {
            continue;
        }
        let number = names.iter().position(|n| *n == row.name).unwrap_or(0);
        let done = run(row)?;
        let (results, agree, code) = match &done.got {
            Ok(got) => {
                let (items, agree) = compare(row, got, &done.tol)?;
                (items, agree, (0, "-"))
            }
            Err(e) => (Vec::new(), false, status(e)),
        };
        if !agree {
            mismatches.push(format!(
                "{label}: the result does not agree with the fixture"
            ));
        }
        let _ = writeln!(
            text,
            "R\t{}\t{number}\t{label}\t{}\t{}\t{}\t{}",
            kind_of(row.name),
            join(&done.args),
            join(&results),
            code.0,
            code.1
        );
        count += 1;
    }
    let _ = writeln!(text, "END\t{count}");
    Ok(Rendered { text, mismatches })
}

/// Prints the results; ends with a failure status when a result does not agree.
pub(crate) fn main() -> ExitCode {
    let rendered = match render() {
        Ok(r) => r,
        Err(e) => {
            let _ = writeln!(std::io::stderr(), "fixture_results: {e}");
            return ExitCode::FAILURE;
        }
    };
    if std::io::stdout()
        .write_all(rendered.text.as_bytes())
        .is_err()
    {
        return ExitCode::FAILURE;
    }
    for m in &rendered.mismatches {
        let _ = writeln!(std::io::stderr(), "fixture_results: {m}");
    }
    if rendered.mismatches.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
