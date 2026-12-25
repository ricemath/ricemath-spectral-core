//! The validation report: replays every fixture row and writes the worst scaled error as JSON.
//!
//! Run: `cargo run --example validation_report [path]`. Without a path the list goes to standard
//! output. One record for each fixture function and type: `name`, `type`, `rows`, `error_rows`,
//! `worst`. `worst` is the largest `abs(result - expected) / (eps * scale)`. Where the fixture
//! `scale` is empty, the rule of the test file that replays the rows gives the scale.

#![expect(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    reason = "tests/common/mod.rs is the fixture reader of the tests; it indexes and unwraps, and the tests allow that"
)]

#[path = "../tests/common/mod.rs"]
mod common;

use core::fmt::Write as _;
use ricemath_spectral_core::{
    AxisKind, Complex, ComplexVariance, Direction, Float, Norm, RealKind, dft_direct, fft,
    fft_scratch_len, fft_u, fftfreq, fftn, fftn_scratch_len, inverse_real_transform, irfft,
    next_fast_len, polar, real_scratch_len, real_transform, rfft, rfftfreq, transform_axes,
    transform_axes_scratch_len,
};
use std::io::Write as _;

/// The result of one function in one type.
struct Record {
    /// The fixture function.
    name: &'static str,
    /// `f64`, `f32` or `exact`.
    kind: &'static str,
    /// The rows replayed.
    rows: usize,
    /// The rows that are an expected error.
    error_rows: usize,
    /// The largest scaled error.
    worst: f64,
}

/// The `i`-th argument of a row.
fn arg(r: &common::Row, i: usize) -> Result<&'static str, String> {
    r.args
        .get(i)
        .copied()
        .ok_or_else(|| format!("row has no argument {i}"))
}

/// The scale of a row from the fixture.
fn fixture_scale(r: &common::Row) -> Result<f64, String> {
    r.scale
        .parse::<f64>()
        .map_err(|e| format!("scale {:?}: {e}", r.scale))
}

/// The largest `abs(got - want) / (eps * scale)`; `None` for the scale means `1 + abs(want)`.
fn worst_of<T: Float>(got: &[T], want: &[f64], scale: Option<f64>) -> Result<f64, String> {
    if got.len() != want.len() {
        return Err(format!("length {} but expected {}", got.len(), want.len()));
    }
    let eps = T::EPSILON.to_f64();
    let mut worst = 0.0_f64;
    for (g, e) in got.iter().zip(want) {
        let s = scale.unwrap_or_else(|| 1.0 + e.abs());
        let w = (g.to_f64() - e).abs() / (eps * s);
        if w.is_nan() {
            return Err("result is not a number".to_string());
        }
        worst = worst.max(w);
    }
    Ok(worst)
}

/// A list of complex numbers from `re,im,re,im,...`.
fn complex<T: Float>(text: &str) -> Vec<Complex<T>> {
    let parts: Vec<f64> = common::list(text);
    parts
        .chunks(2)
        .map(|p| {
            let at = |i: usize| p.get(i).copied().unwrap_or(0.0);
            Complex::new(T::from_f64(at(0)), T::from_f64(at(1)))
        })
        .collect()
}

/// The real and imaginary parts, one after the other.
fn parts<T: Float>(v: &[Complex<T>]) -> Vec<T> {
    v.iter().flat_map(|c| [c.re, c.im]).collect()
}

/// The direction of a fixture word.
fn direction(name: &str) -> Direction {
    if name == "forward" {
        Direction::Forward
    } else {
        Direction::Inverse
    }
}

/// The normalisation of a fixture word.
fn norm_of(name: &str) -> Norm {
    match name {
        "backward" => Norm::Backward,
        "ortho" => Norm::Ortho,
        _ => Norm::Forward,
    }
}

/// The kind of one axis from its fixture word.
fn kind_of(name: &str) -> Result<AxisKind, String> {
    let real = |k| Ok(AxisKind::Real(k));
    match name {
        "none" => Ok(AxisKind::None),
        "fft" => Ok(AxisKind::Fourier(Direction::Forward)),
        "dct1" => real(RealKind::Dct1),
        "dct2" => real(RealKind::Dct2),
        "dct3" => real(RealKind::Dct3),
        "dct4" => real(RealKind::Dct4),
        "dst1" => real(RealKind::Dst1),
        "dst2" => real(RealKind::Dst2),
        "dst3" => real(RealKind::Dst3),
        "dst4" => real(RealKind::Dst4),
        other => Err(format!("kind {other}")),
    }
}

/// The kind of a real transform from its fixture word.
fn real_kind(name: &str) -> Result<RealKind, String> {
    match kind_of(name)? {
        AxisKind::Real(k) => Ok(k),
        _ => Err(format!("real kind {name}")),
    }
}

/// `dft`: the fast transform against the fixture.
fn run_dft<T: Float>() -> Result<(usize, f64), String> {
    let rows = common::rows("dft");
    let mut worst = 0.0_f64;
    for r in &rows {
        let x = complex::<T>(arg(r, 2)?);
        let mut out = vec![Complex::ZERO; x.len()];
        let mut scratch = vec![Complex::ZERO; fft_scratch_len(x.len())];
        let (way, norm) = (direction(arg(r, 0)?), norm_of(arg(r, 1)?));
        fft(&x, way, norm, &mut out, &mut scratch).map_err(|e| e.to_string())?;
        let want: Vec<f64> = common::list(r.value);
        worst = worst.max(worst_of(&parts(&out), &want, Some(fixture_scale(r)?))?);
    }
    Ok((rows.len(), worst))
}

/// `dft_u`: the output variances against the fixture.
fn run_dft_u<T: Float>() -> Result<(usize, f64), String> {
    let rows = common::rows("dft_u");
    let mut worst = 0.0_f64;
    for r in &rows {
        let std_dev = complex::<T>(arg(r, 1)?);
        let n = std_dev.len();
        let x = vec![Complex::new(T::ONE, T::ZERO); n];
        let mut out = vec![Complex::ZERO; n];
        let mut variance = vec![ComplexVariance::ZERO; n];
        let mut scratch = vec![Complex::ZERO; fft_scratch_len(n)];
        let way = direction(arg(r, 0)?);
        fft_u(
            &x,
            &std_dev,
            way,
            Norm::Backward,
            &mut out,
            &mut variance,
            &mut scratch,
        )
        .map_err(|e| e.to_string())?;
        let mut got: Vec<T> = variance
            .iter()
            .flat_map(|v| [v.re, v.im, v.covariance])
            .collect();
        if way == Direction::Inverse {
            let len = T::from_f64(f64::from(u32::try_from(n).map_err(|e| e.to_string())?));
            for v in &mut got {
                *v = *v * len * len;
            }
        }
        let want: Vec<f64> = common::list(r.value);
        worst = worst.max(worst_of(&got, &want, Some(fixture_scale(r)?))?);
    }
    Ok((rows.len(), worst))
}

/// `rfft`: the real input transform against the fixture.
fn run_rfft<T: Float>() -> Result<(usize, f64), String> {
    let rows = common::rows("rfft");
    let mut worst = 0.0_f64;
    for r in &rows {
        let x: Vec<T> = common::list::<f64>(arg(r, 0)?)
            .into_iter()
            .map(T::from_f64)
            .collect();
        let mut out = vec![Complex::ZERO; x.len() / 2 + 1];
        let mut scratch = vec![Complex::ZERO; fft_scratch_len(x.len())];
        rfft(&x, Norm::Backward, &mut out, &mut scratch).map_err(|e| e.to_string())?;
        let want: Vec<f64> = common::list(r.value);
        worst = worst.max(worst_of(&parts(&out), &want, Some(fixture_scale(r)?))?);
    }
    Ok((rows.len(), worst))
}

/// `fftn`: the transform along chosen axes against the fixture.
fn run_fftn<T: Float>() -> Result<(usize, f64), String> {
    let rows = common::rows("fftn");
    let mut worst = 0.0_f64;
    for r in &rows {
        let shape: Vec<usize> = common::list(arg(r, 0)?);
        let axes: Vec<usize> = common::list(arg(r, 1)?);
        let x = complex::<T>(arg(r, 2)?);
        let mut out = vec![Complex::ZERO; x.len()];
        let mut scratch = vec![Complex::ZERO; fftn_scratch_len(&shape, &axes)];
        let (way, norm) = (Direction::Forward, Norm::Backward);
        fftn(&x, &shape, &axes, way, norm, &mut out, &mut scratch).map_err(|e| e.to_string())?;
        let want: Vec<f64> = common::list(r.value);
        worst = worst.max(worst_of(&parts(&out), &want, Some(fixture_scale(r)?))?);
    }
    Ok((rows.len(), worst))
}

/// `fftfreq` or `rfftfreq`: the scale is the largest of 1 and the expected values.
fn run_freq<T: Float>(name: &'static str) -> Result<(usize, f64), String> {
    let rows = common::rows(name);
    let mut worst = 0.0_f64;
    for r in &rows {
        let n: usize = arg(r, 0)?.parse().map_err(|e| format!("n: {e}"))?;
        let spacing = T::from_f64(arg(r, 1)?.parse().map_err(|e| format!("spacing: {e}"))?);
        let want: Vec<f64> = common::list(r.value);
        let mut out = vec![T::ZERO; want.len()];
        if name == "fftfreq" {
            fftfreq(spacing, &mut out).map_err(|e| e.to_string())?;
        } else {
            rfftfreq(n, spacing, &mut out).map_err(|e| e.to_string())?;
        }
        let big = want.iter().fold(1.0_f64, |a, b| a.max(b.abs()));
        worst = worst.max(worst_of(&out, &want, Some(big))?);
    }
    Ok((rows.len(), worst))
}

/// `mixed`: a different transform on each axis against the fixture.
fn run_mixed<T: Float>() -> Result<(usize, f64), String> {
    let rows = common::rows("mixed");
    let mut worst = 0.0_f64;
    for r in &rows {
        let shape: Vec<usize> = common::list(arg(r, 0)?);
        let kinds = arg(r, 1)?
            .split(',')
            .map(kind_of)
            .collect::<Result<Vec<_>, _>>()?;
        let x = complex::<T>(arg(r, 2)?);
        let mut out = vec![Complex::ZERO; x.len()];
        let mut scratch = vec![Complex::ZERO; transform_axes_scratch_len(&shape, &kinds)];
        transform_axes(&x, &shape, &kinds, Norm::Backward, &mut out, &mut scratch)
            .map_err(|e| e.to_string())?;
        let want: Vec<f64> = common::list(r.value);
        worst = worst.max(worst_of(&parts(&out), &want, Some(fixture_scale(r)?))?);
    }
    Ok((rows.len(), worst))
}

/// `real_transform`: the cosine and sine transforms against the fixture.
fn run_real<T: Float>() -> Result<(usize, f64), String> {
    let rows = common::rows("real_transform");
    let mut worst = 0.0_f64;
    for r in &rows {
        let kind = real_kind(arg(r, 0)?)?;
        let x: Vec<T> = common::list::<f64>(arg(r, 1)?)
            .into_iter()
            .map(T::from_f64)
            .collect();
        let mut out = vec![T::ZERO; x.len()];
        let mut scratch = vec![Complex::ZERO; real_scratch_len(x.len(), kind)];
        real_transform(&x, kind, Norm::Backward, &mut out, &mut scratch)
            .map_err(|e| e.to_string())?;
        let want: Vec<f64> = common::list(r.value);
        worst = worst.max(worst_of(&out, &want, Some(fixture_scale(r)?))?);
    }
    Ok((rows.len(), worst))
}

/// `polar`: the scale is `1 + abs(expected)`, the rule of `tests/polar.rs`.
fn run_polar<T: Float>() -> Result<(usize, f64), String> {
    let rows = common::rows("polar");
    let mut worst = 0.0_f64;
    for r in &rows {
        let v: Vec<T> = r
            .args
            .iter()
            .map(|a| {
                a.parse::<f64>()
                    .map(T::from_f64)
                    .map_err(|e| format!("polar: {e}"))
            })
            .collect::<Result<_, _>>()?;
        let at = |i: usize| {
            v.get(i)
                .copied()
                .ok_or_else(|| "polar: short row".to_string())
        };
        let variance = ComplexVariance {
            re: at(2)?,
            im: at(3)?,
            covariance: at(4)?,
        };
        let p = polar(Complex::new(at(0)?, at(1)?), variance).map_err(|e| e.to_string())?;
        let got = [p.amplitude, p.amplitude_std_dev, p.phase, p.phase_std_dev];
        let want: Vec<f64> = common::list(r.value);
        worst = worst.max(worst_of(&got, &want, None)?);
    }
    Ok((rows.len(), worst))
}

/// `next_fast_len`: an exact result; one difference is an error.
fn run_next_fast_len() -> Result<usize, String> {
    let rows = common::rows("next_fast_len");
    for r in &rows {
        let n: usize = arg(r, 0)?.parse().map_err(|e| format!("n: {e}"))?;
        let got = next_fast_len(n).map_err(|e| e.to_string())?.to_string();
        if got != r.value {
            return Err(format!("next_fast_len({n}) = {got}, expected {}", r.value));
        }
    }
    Ok(rows.len())
}

/// `dft_direct`: the direct sum against the `dft` fixture rows.
fn run_dft_direct<T: Float>() -> Result<(usize, f64), String> {
    let rows = common::rows("dft");
    let mut worst = 0.0_f64;
    for r in &rows {
        let x = complex::<T>(arg(r, 2)?);
        let mut out = vec![Complex::ZERO; x.len()];
        let (way, norm) = (direction(arg(r, 0)?), norm_of(arg(r, 1)?));
        dft_direct(&x, way, norm, &mut out).map_err(|e| e.to_string())?;
        let want: Vec<f64> = common::list(r.value);
        worst = worst.max(worst_of(&parts(&out), &want, Some(fixture_scale(r)?))?);
    }
    Ok((rows.len(), worst))
}

/// `irfft`: the inverse of each `rfft` fixture row gives back the real input of the row.
fn run_irfft<T: Float>() -> Result<(usize, f64), String> {
    let rows = common::rows("rfft");
    let mut worst = 0.0_f64;
    for r in &rows {
        let want: Vec<f64> = common::list(arg(r, 0)?);
        let x = complex::<T>(r.value);
        let mut out = vec![T::ZERO; want.len()];
        let mut scratch = vec![Complex::ZERO; fft_scratch_len(want.len())];
        irfft(&x, Norm::Backward, &mut out, &mut scratch).map_err(|e| e.to_string())?;
        worst = worst.max(worst_of(&out, &want, Some(fixture_scale(r)?))?);
    }
    Ok((rows.len(), worst))
}

/// `inverse_real_transform`: the inverse of each `real_transform` row gives back its input.
fn run_inverse_real<T: Float>() -> Result<(usize, f64), String> {
    let rows = common::rows("real_transform");
    let mut worst = 0.0_f64;
    for r in &rows {
        let kind = real_kind(arg(r, 0)?)?;
        let want: Vec<f64> = common::list(arg(r, 1)?);
        let x: Vec<T> = common::list::<f64>(r.value)
            .into_iter()
            .map(T::from_f64)
            .collect();
        let mut out = vec![T::ZERO; x.len()];
        let mut scratch = vec![Complex::ZERO; real_scratch_len(x.len(), kind)];
        inverse_real_transform(&x, kind, Norm::Backward, &mut out, &mut scratch)
            .map_err(|e| e.to_string())?;
        worst = worst.max(worst_of(&out, &want, Some(fixture_scale(r)?))?);
    }
    Ok((rows.len(), worst))
}

/// The records of one function in both types.
fn both(
    name: &'static str,
    f64_run: Result<(usize, f64), String>,
    f32_run: Result<(usize, f64), String>,
) -> Result<Vec<Record>, String> {
    let mut out = Vec::new();
    for (kind, run) in [("f64", f64_run), ("f32", f32_run)] {
        let (rows, worst) = run.map_err(|e| format!("{name} {kind}: {e}"))?;
        out.push(Record {
            name,
            kind,
            rows,
            error_rows: 0,
            worst,
        });
    }
    Ok(out)
}

/// All records, in the order of the fixture functions.
fn records() -> Result<Vec<Record>, String> {
    let mut all = Vec::new();
    all.extend(both("dft", run_dft::<f64>(), run_dft::<f32>())?);
    all.extend(both("dft_u", run_dft_u::<f64>(), run_dft_u::<f32>())?);
    all.extend(both(
        "fftfreq",
        run_freq::<f64>("fftfreq"),
        run_freq::<f32>("fftfreq"),
    )?);
    all.extend(both("fftn", run_fftn::<f64>(), run_fftn::<f32>())?);
    all.extend(both("mixed", run_mixed::<f64>(), run_mixed::<f32>())?);
    let rows = run_next_fast_len()?;
    all.push(Record {
        name: "next_fast_len",
        kind: "exact",
        rows,
        error_rows: 0,
        worst: 0.0,
    });
    all.extend(both("polar", run_polar::<f64>(), run_polar::<f32>())?);
    all.extend(both(
        "real_transform",
        run_real::<f64>(),
        run_real::<f32>(),
    )?);
    all.extend(both("rfft", run_rfft::<f64>(), run_rfft::<f32>())?);
    all.extend(both(
        "rfftfreq",
        run_freq::<f64>("rfftfreq"),
        run_freq::<f32>("rfftfreq"),
    )?);
    all.extend(both(
        "dft_direct",
        run_dft_direct::<f64>(),
        run_dft_direct::<f32>(),
    )?);
    all.extend(both("fft", run_dft::<f64>(), run_dft::<f32>())?);
    all.extend(both(
        "inverse_real_transform",
        run_inverse_real::<f64>(),
        run_inverse_real::<f32>(),
    )?);
    all.extend(both("irfft", run_irfft::<f64>(), run_irfft::<f32>())?);
    all.extend(both(
        "transform_axes",
        run_mixed::<f64>(),
        run_mixed::<f32>(),
    )?);
    Ok(all)
}

/// The JSON text of the records.
fn json(all: &[Record]) -> Result<String, core::fmt::Error> {
    let mut text = String::from("[\n");
    for (i, r) in all.iter().enumerate() {
        let comma = if i + 1 < all.len() { "," } else { "" };
        writeln!(
            text,
            "  {{\"name\":\"{}\",\"type\":\"{}\",\"rows\":{},\"error_rows\":{},\"worst\":{:?}}}{comma}",
            r.name, r.kind, r.rows, r.error_rows, r.worst
        )?;
    }
    text.push_str("]\n");
    Ok(text)
}

/// Writes the report to the path of the first argument, or to standard output.
fn main() -> Result<(), String> {
    let text = json(&records()?).map_err(|e| e.to_string())?;
    match std::env::args().nth(1) {
        Some(path) => std::fs::write(&path, text).map_err(|e| format!("{path}: {e}")),
        None => std::io::stdout()
            .write_all(text.as_bytes())
            .map_err(|e| e.to_string()),
    }
}
