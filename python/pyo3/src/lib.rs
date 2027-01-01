//! `PyO3` binding of `ricemath-spectral-core`.
//!
//! The module `ricemath_spectral_core_pyo3` exposes the public transform families.
//! It uses the Rust function names. A complex number is a Python `complex`. Give `std_dev` to get
//! the pair `(values, uncertainties)`. An error is `SpectralError` (a `ValueError`) with the
//! attribute `name`: the name of the argument. A result that does not fit is
//! `SpectralOverflowError`.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyComplex, PyList, PyTuple};
use ricemath_spectral_core as core;
use ricemath_spectral_core::{
    AxisKind, Complex, ComplexVariance, Direction, Norm, RealKind, WalshOrder,
};

pyo3::create_exception!(
    ricemath_spectral_core_pyo3,
    SpectralError,
    PyValueError,
    "A core error. The attribute `name` is the argument name."
);
pyo3::create_exception!(
    ricemath_spectral_core_pyo3,
    SpectralOverflowError,
    SpectralError,
    "A result that does not fit. The attribute `name` is the function name."
);

/// Make the Python error of a core error. The attribute `name` holds the argument name.
fn to_py(py: Python<'_>, e: core::Error) -> PyErr {
    let (err, name) = match e {
        core::Error::InvalidInput { name, .. } | core::Error::Length { name, .. } => {
            (SpectralError::new_err(e.to_string()), name)
        }
        core::Error::Overflow { function } => {
            (SpectralOverflowError::new_err(e.to_string()), function)
        }
        _ => (SpectralError::new_err(e.to_string()), "unknown"),
    };
    // The attribute is set for information; a failure to set it keeps the main error.
    let _ = err.value(py).setattr("name", name);
    err
}

/// The error for a bad argument of the binding itself.
fn bad(py: Python<'_>, name: &'static str, reason: &'static str) -> PyErr {
    to_py(py, core::Error::InvalidInput { name, reason })
}

fn direction(py: Python<'_>, s: &str) -> PyResult<Direction> {
    match s {
        "forward" => Ok(Direction::Forward),
        "inverse" => Ok(Direction::Inverse),
        _ => Err(bad(py, "direction", "must be forward or inverse")),
    }
}

fn norm(py: Python<'_>, s: &str) -> PyResult<Norm> {
    match s {
        "backward" => Ok(Norm::Backward),
        "ortho" => Ok(Norm::Ortho),
        "forward" => Ok(Norm::Forward),
        _ => Err(bad(py, "norm", "must be backward, ortho or forward")),
    }
}

fn one_complex(o: &Bound<'_, PyAny>) -> PyResult<Complex<f64>> {
    Ok(Complex::new(
        o.getattr("real")?.extract()?,
        o.getattr("imag")?.extract()?,
    ))
}

fn complex_list(o: &Bound<'_, PyAny>) -> PyResult<Vec<Complex<f64>>> {
    o.try_iter()?.map(|i| one_complex(&i?)).collect()
}

fn real_list(o: &Bound<'_, PyAny>) -> PyResult<Vec<f64>> {
    o.try_iter()?.map(|i| i?.extract::<f64>()).collect()
}

/// A sequence, or one value that serves for each of `n` samples.
fn spread<T: Copy>(
    o: &Bound<'_, PyAny>,
    n: usize,
    list: fn(&Bound<'_, PyAny>) -> PyResult<Vec<T>>,
    one: fn(&Bound<'_, PyAny>) -> PyResult<T>,
) -> PyResult<Vec<T>> {
    if o.try_iter().is_ok() {
        list(o)
    } else {
        Ok(vec![one(o)?; n])
    }
}

fn complex_out<'py>(py: Python<'py>, v: &[Complex<f64>]) -> PyResult<Bound<'py, PyList>> {
    PyList::new(
        py,
        v.iter().map(|c| PyComplex::from_doubles(py, c.re, c.im)),
    )
}

fn variance_out<'py>(py: Python<'py>, v: &[ComplexVariance<f64>]) -> PyResult<Bound<'py, PyList>> {
    PyList::new(
        py,
        v.iter()
            .map(|c| PyTuple::new(py, [c.re, c.im, c.covariance]))
            .collect::<PyResult<Vec<_>>>()?,
    )
}

fn pair<'py>(
    py: Python<'py>,
    a: Bound<'py, PyList>,
    b: Bound<'py, PyList>,
) -> PyResult<Bound<'py, PyAny>> {
    Ok(PyTuple::new(py, [a.into_any(), b.into_any()])?.into_any())
}

/// Fourier transform of complex samples.
#[pyfunction]
#[pyo3(signature = (x, direction_name="forward", norm_name="backward", *, std_dev=None))]
fn fft<'py>(
    py: Python<'py>,
    x: &Bound<'py, PyAny>,
    direction_name: &str,
    norm_name: &str,
    std_dev: Option<&Bound<'py, PyAny>>,
) -> PyResult<Bound<'py, PyAny>> {
    let (d, nm) = (direction(py, direction_name)?, norm(py, norm_name)?);
    let x = complex_list(x)?;
    let n = x.len();
    let mut out = vec![Complex::ZERO; n];
    let mut scratch = vec![Complex::ZERO; core::fft_scratch_len(n)];
    match std_dev {
        None => {
            core::fft(&x, d, nm, &mut out, &mut scratch).map_err(|e| to_py(py, e))?;
            Ok(complex_out(py, &out)?.into_any())
        }
        Some(s) => {
            let s = spread(s, n, complex_list, one_complex)?;
            let mut var = vec![ComplexVariance::ZERO; n];
            core::fft_u(&x, &s, d, nm, &mut out, &mut var, &mut scratch)
                .map_err(|e| to_py(py, e))?;
            pair(py, complex_out(py, &out)?, variance_out(py, &var)?)
        }
    }
}

/// Fourier transform of real samples; the result has `n // 2 + 1` values.
#[pyfunction]
#[pyo3(signature = (x, norm_name="backward", *, std_dev=None))]
fn rfft<'py>(
    py: Python<'py>,
    x: &Bound<'py, PyAny>,
    norm_name: &str,
    std_dev: Option<&Bound<'py, PyAny>>,
) -> PyResult<Bound<'py, PyAny>> {
    let nm = norm(py, norm_name)?;
    let x = real_list(x)?;
    let n = x.len();
    let mut out = vec![Complex::ZERO; n / 2 + 1];
    let mut scratch = vec![Complex::ZERO; core::fft_scratch_len(n)];
    match std_dev {
        None => {
            core::rfft(&x, nm, &mut out, &mut scratch).map_err(|e| to_py(py, e))?;
            Ok(complex_out(py, &out)?.into_any())
        }
        Some(s) => {
            let s = spread(s, n, real_list, |o| o.extract::<f64>())?;
            let mut var = vec![ComplexVariance::ZERO; out.len()];
            core::rfft_u(&x, &s, nm, &mut out, &mut var, &mut scratch).map_err(|e| to_py(py, e))?;
            pair(py, complex_out(py, &out)?, variance_out(py, &var)?)
        }
    }
}

/// Inverse of `rfft`: `n` real samples from `n // 2 + 1` complex values.
#[pyfunction]
#[pyo3(signature = (x, n, norm_name="backward", *, std_dev=None))]
fn irfft<'py>(
    py: Python<'py>,
    x: &Bound<'py, PyAny>,
    n: usize,
    norm_name: &str,
    std_dev: Option<&Bound<'py, PyAny>>,
) -> PyResult<Bound<'py, PyAny>> {
    let nm = norm(py, norm_name)?;
    let x = complex_list(x)?;
    let mut out = vec![0.0; n];
    let mut scratch = vec![Complex::ZERO; core::fft_scratch_len(n)];
    if let Some(s) = std_dev {
        let s = spread(s, x.len(), complex_list, one_complex)?;
        let mut u = vec![0.0; n];
        core::irfft_u(&x, &s, nm, &mut out, &mut u, &mut scratch).map_err(|e| to_py(py, e))?;
        return pair(py, PyList::new(py, out)?, PyList::new(py, u)?);
    }
    core::irfft(&x, nm, &mut out, &mut scratch).map_err(|e| to_py(py, e))?;
    Ok(PyList::new(py, out)?.into_any())
}

/// The smallest fast length that is at least `n`.
#[pyfunction]
fn next_fast_len(py: Python<'_>, n: usize) -> PyResult<usize> {
    core::next_fast_len(n).map_err(|e| to_py(py, e))
}

/// The sample frequencies of a transform of length `n`.
#[pyfunction]
#[pyo3(signature = (n, spacing=1.0))]
fn fftfreq(py: Python<'_>, n: usize, spacing: f64) -> PyResult<Vec<f64>> {
    let mut out = vec![0.0; n];
    core::fftfreq(spacing, &mut out).map_err(|e| to_py(py, e))?;
    Ok(out)
}

fn real_kind(py: Python<'_>, name: &str) -> PyResult<RealKind> {
    match name {
        "dct1" => Ok(RealKind::Dct1),
        "dct2" => Ok(RealKind::Dct2),
        "dct3" => Ok(RealKind::Dct3),
        "dct4" => Ok(RealKind::Dct4),
        "dct5" => Ok(RealKind::Dct5),
        "dct6" => Ok(RealKind::Dct6),
        "dct7" => Ok(RealKind::Dct7),
        "dct8" => Ok(RealKind::Dct8),
        "dst1" => Ok(RealKind::Dst1),
        "dst2" => Ok(RealKind::Dst2),
        "dst3" => Ok(RealKind::Dst3),
        "dst4" => Ok(RealKind::Dst4),
        "dst5" => Ok(RealKind::Dst5),
        "dst6" => Ok(RealKind::Dst6),
        "dst7" => Ok(RealKind::Dst7),
        "dst8" => Ok(RealKind::Dst8),
        _ => Err(bad(py, "kind", "must name a cosine or sine kind")),
    }
}

fn axis_kind(py: Python<'_>, name: &str) -> PyResult<AxisKind> {
    match name {
        "none" => Ok(AxisKind::None),
        "fft" => Ok(AxisKind::Fourier(Direction::Forward)),
        "ifft" => Ok(AxisKind::Fourier(Direction::Inverse)),
        _ => real_kind(py, name).map(AxisKind::Real),
    }
}

fn order(py: Python<'_>, name: &str) -> PyResult<WalshOrder> {
    match name {
        "natural" => Ok(WalshOrder::Natural),
        "sequency" => Ok(WalshOrder::Sequency),
        _ => Err(bad(py, "order", "must be natural or sequency")),
    }
}

/// Check the shape before an output or scratch allocation.
fn shape_len(py: Python<'_>, shape: &[usize], axes: &[usize]) -> PyResult<(usize, usize)> {
    if shape.is_empty() || shape.contains(&0) {
        return Err(bad(py, "shape", "must have positive dimensions"));
    }
    let mut total = 1_usize;
    for n in shape {
        total = total
            .checked_mul(*n)
            .ok_or_else(|| to_py(py, core::Error::Overflow { function: "shape" }))?;
    }
    for (i, axis) in axes.iter().enumerate() {
        if *axis >= shape.len() || axes.get(..i).is_some_and(|prior| prior.contains(axis)) {
            return Err(bad(py, "axes", "must be distinct and in range"));
        }
    }
    let last = axes.last().and_then(|axis| shape.get(*axis));
    let half = last.map_or(total, |n| total / n * (n / 2 + 1));
    Ok((total, half))
}

/// Fourier transform of complex samples.
#[pyfunction]
#[pyo3(signature = (x, direction_name="forward", norm_name="backward", *, std_dev=None))]
fn dft_direct<'py>(
    py: Python<'py>,
    x: &Bound<'py, PyAny>,
    direction_name: &str,
    norm_name: &str,
    std_dev: Option<&Bound<'py, PyAny>>,
) -> PyResult<Bound<'py, PyAny>> {
    let x = complex_list(x)?;
    let (d, nm) = (direction(py, direction_name)?, norm(py, norm_name)?);
    let mut out = vec![Complex::ZERO; x.len()];

    if let Some(s) = std_dev {
        let s = spread(s, x.len(), complex_list, one_complex)?;
        let mut var = vec![ComplexVariance::ZERO; x.len()];
        core::dft_direct_u(&x, &s, d, nm, &mut out, &mut var).map_err(|e| to_py(py, e))?;
        pair(py, complex_out(py, &out)?, variance_out(py, &var)?)
    } else {
        core::dft_direct(&x, d, nm, &mut out).map_err(|e| to_py(py, e))?;
        Ok(complex_out(py, &out)?.into_any())
    }
}

/// Fourier transform of complex samples.
#[pyfunction]
#[pyo3(signature = (x, offsets, direction_name="forward", norm_name="backward", *, std_dev=None))]
fn fft_batch<'py>(
    py: Python<'py>,
    x: &Bound<'py, PyAny>,
    offsets: &Bound<'py, PyAny>,
    direction_name: &str,
    norm_name: &str,
    std_dev: Option<&Bound<'py, PyAny>>,
) -> PyResult<Bound<'py, PyAny>> {
    let offsets: Vec<usize> = offsets.extract()?;
    let x = complex_list(x)?;
    let (d, nm) = (direction(py, direction_name)?, norm(py, norm_name)?);
    let mut out = vec![Complex::ZERO; x.len()];
    let mut scratch = vec![Complex::ZERO; core::fft_batch_scratch_len(&offsets)];
    if let Some(s) = std_dev {
        let s = spread(s, x.len(), complex_list, one_complex)?;
        let mut var = vec![ComplexVariance::ZERO; x.len()];
        core::fft_batch_u(&x, &s, &offsets, d, nm, &mut out, &mut var, &mut scratch)
            .map_err(|e| to_py(py, e))?;
        pair(py, complex_out(py, &out)?, variance_out(py, &var)?)
    } else {
        core::fft_batch(&x, &offsets, d, nm, &mut out, &mut scratch).map_err(|e| to_py(py, e))?;
        Ok(complex_out(py, &out)?.into_any())
    }
}

/// Real transform of real samples.
#[pyfunction]
#[pyo3(signature = (x, kind, norm_name="backward", *, std_dev=None))]
fn real_transform<'py>(
    py: Python<'py>,
    x: &Bound<'py, PyAny>,
    kind: &str,
    norm_name: &str,
    std_dev: Option<&Bound<'py, PyAny>>,
) -> PyResult<Bound<'py, PyAny>> {
    let x = real_list(x)?;
    let nm = norm(py, norm_name)?;
    let kind = real_kind(py, kind)?;
    let mut scratch = vec![Complex::ZERO; core::real_scratch_len(x.len(), kind)];
    let mut out = vec![0.0; x.len()];
    if let Some(s) = std_dev {
        let s = spread(s, x.len(), real_list, |o| o.extract::<f64>())?;
        let mut u = vec![0.0; x.len()];
        core::real_transform_u(&x, &s, kind, nm, &mut out, &mut u, &mut scratch)
            .map_err(|e| to_py(py, e))?;
        return pair(py, PyList::new(py, out)?, PyList::new(py, u)?);
    }
    core::real_transform(&x, kind, nm, &mut out, &mut scratch).map_err(|e| to_py(py, e))?;
    Ok(PyList::new(py, out)?.into_any())
}

/// Inverse real transform of real samples.
#[pyfunction]
#[pyo3(signature = (x, kind, norm_name="backward"))]
fn inverse_real_transform<'py>(
    py: Python<'py>,
    x: &Bound<'py, PyAny>,
    kind: &str,
    norm_name: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let x = real_list(x)?;
    let nm = norm(py, norm_name)?;
    let kind = real_kind(py, kind)?;
    let mut scratch = vec![Complex::ZERO; core::real_scratch_len(x.len(), kind)];
    let mut out = vec![0.0; x.len()];
    core::inverse_real_transform(&x, kind, nm, &mut out, &mut scratch).map_err(|e| to_py(py, e))?;
    Ok(PyList::new(py, out)?.into_any())
}

/// Hartley of real samples.
#[pyfunction]
#[pyo3(signature = (x, norm_name="backward", *, std_dev=None))]
fn hartley<'py>(
    py: Python<'py>,
    x: &Bound<'py, PyAny>,
    norm_name: &str,
    std_dev: Option<&Bound<'py, PyAny>>,
) -> PyResult<Bound<'py, PyAny>> {
    let x = real_list(x)?;
    let nm = norm(py, norm_name)?;

    let mut out = vec![0.0; x.len()];
    if let Some(s) = std_dev {
        let s = spread(s, x.len(), real_list, |o| o.extract::<f64>())?;
        let mut u = vec![0.0; x.len()];
        core::hartley_u(&x, &s, nm, &mut out, &mut u).map_err(|e| to_py(py, e))?;
        return pair(py, PyList::new(py, out)?, PyList::new(py, u)?);
    }
    core::hartley(&x, nm, &mut out).map_err(|e| to_py(py, e))?;
    Ok(PyList::new(py, out)?.into_any())
}

/// Inverse hartley of real samples.
#[pyfunction]
#[pyo3(signature = (x, norm_name="backward"))]
fn inverse_hartley<'py>(
    py: Python<'py>,
    x: &Bound<'py, PyAny>,
    norm_name: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let x = real_list(x)?;
    let nm = norm(py, norm_name)?;

    let mut out = vec![0.0; x.len()];
    core::inverse_hartley(&x, nm, &mut out).map_err(|e| to_py(py, e))?;
    Ok(PyList::new(py, out)?.into_any())
}

/// Walsh hadamard of real samples.
#[pyfunction]
#[pyo3(signature = (x, order_name="natural", norm_name="backward"))]
fn walsh_hadamard<'py>(
    py: Python<'py>,
    x: &Bound<'py, PyAny>,
    order_name: &str,
    norm_name: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let x = real_list(x)?;
    let nm = norm(py, norm_name)?;
    let kind = order(py, order_name)?;

    let mut out = vec![0.0; x.len()];
    core::walsh_hadamard(&x, kind, nm, &mut out).map_err(|e| to_py(py, e))?;
    Ok(PyList::new(py, out)?.into_any())
}

/// Inverse walsh hadamard of real samples.
#[pyfunction]
#[pyo3(signature = (x, order_name="natural", norm_name="backward"))]
fn inverse_walsh_hadamard<'py>(
    py: Python<'py>,
    x: &Bound<'py, PyAny>,
    order_name: &str,
    norm_name: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let x = real_list(x)?;
    let nm = norm(py, norm_name)?;
    let kind = order(py, order_name)?;

    let mut out = vec![0.0; x.len()];
    core::inverse_walsh_hadamard(&x, kind, nm, &mut out).map_err(|e| to_py(py, e))?;
    Ok(PyList::new(py, out)?.into_any())
}

/// MDCT with a caller-supplied window.
#[pyfunction]
fn mdct(py: Python<'_>, x: &Bound<'_, PyAny>, window: &Bound<'_, PyAny>) -> PyResult<Vec<f64>> {
    let x = real_list(x)?;
    let window = real_list(window)?;
    let mut out = vec![0.0; x.len() / 2];
    core::mdct(&x, &window, &mut out).map_err(|e| to_py(py, e))?;
    Ok(out)
}

/// IMDCT with a caller-supplied window.
#[pyfunction]
fn imdct(py: Python<'_>, x: &Bound<'_, PyAny>, window: &Bound<'_, PyAny>) -> PyResult<Vec<f64>> {
    let x = real_list(x)?;
    let window = real_list(window)?;
    let mut out = vec![
        0.0;
        x.len()
            .checked_mul(2)
            .ok_or_else(|| bad(py, "x", "length must fit"))?
    ];
    core::imdct(&x, &window, &mut out).map_err(|e| to_py(py, e))?;
    Ok(out)
}

/// Fftn in C storage order.
#[pyfunction]
#[pyo3(signature = (x, shape, axes, direction_name="forward", norm_name="backward", *, std_dev=None))]
fn fftn<'py>(
    py: Python<'py>,
    x: &Bound<'py, PyAny>,
    shape: &Bound<'py, PyAny>,
    axes: &Bound<'py, PyAny>,
    direction_name: &str,
    norm_name: &str,
    std_dev: Option<&Bound<'py, PyAny>>,
) -> PyResult<Bound<'py, PyAny>> {
    let shape: Vec<usize> = shape.extract()?;
    let axes: Vec<usize> = axes.extract()?;
    let x = complex_list(x)?;
    let nm = norm(py, norm_name)?;
    let _ = shape_len(py, &shape, &axes)?;
    let d = direction(py, direction_name)?;
    let mut scratch = vec![Complex::ZERO; core::fftn_scratch_len(&shape, &axes)];
    let mut out = vec![Complex::ZERO; x.len()];
    if let Some(s) = std_dev {
        let s = spread(s, x.len(), complex_list, one_complex)?;
        let mut u = vec![ComplexVariance::ZERO; out.len()];
        core::fftn_u(
            &x,
            &s,
            &shape,
            &axes,
            (d, nm),
            &mut out,
            &mut u,
            &mut scratch,
        )
        .map_err(|e| to_py(py, e))?;
        return pair(py, complex_out(py, &out)?, variance_out(py, &u)?);
    }
    core::fftn(&x, &shape, &axes, d, nm, &mut out, &mut scratch).map_err(|e| to_py(py, e))?;
    Ok(complex_out(py, &out)?.into_any())
}

/// Rfftn in C storage order.
#[pyfunction]
#[pyo3(signature = (x, shape, axes, norm_name="backward", *, std_dev=None))]
fn rfftn<'py>(
    py: Python<'py>,
    x: &Bound<'py, PyAny>,
    shape: &Bound<'py, PyAny>,
    axes: &Bound<'py, PyAny>,
    norm_name: &str,
    std_dev: Option<&Bound<'py, PyAny>>,
) -> PyResult<Bound<'py, PyAny>> {
    let shape: Vec<usize> = shape.extract()?;
    let axes: Vec<usize> = axes.extract()?;
    let x = real_list(x)?;
    let nm = norm(py, norm_name)?;
    let (_total, half) = shape_len(py, &shape, &axes)?;
    let mut scratch = vec![Complex::ZERO; core::rfftn_scratch_len(&shape, &axes)];
    let mut out = vec![Complex::ZERO; half];
    if let Some(s) = std_dev {
        let s = spread(s, x.len(), real_list, |o| o.extract::<f64>())?;
        let mut u = vec![ComplexVariance::ZERO; out.len()];
        core::rfftn_u(&x, &s, &shape, &axes, nm, &mut out, &mut u, &mut scratch)
            .map_err(|e| to_py(py, e))?;
        return pair(py, complex_out(py, &out)?, variance_out(py, &u)?);
    }
    core::rfftn(&x, &shape, &axes, nm, &mut out, &mut scratch).map_err(|e| to_py(py, e))?;
    Ok(complex_out(py, &out)?.into_any())
}

/// Irfftn in C storage order.
#[pyfunction]
#[pyo3(signature = (x, shape, axes, norm_name="backward", *, std_dev=None))]
fn irfftn<'py>(
    py: Python<'py>,
    x: &Bound<'py, PyAny>,
    shape: &Bound<'py, PyAny>,
    axes: &Bound<'py, PyAny>,
    norm_name: &str,
    std_dev: Option<&Bound<'py, PyAny>>,
) -> PyResult<Bound<'py, PyAny>> {
    let shape: Vec<usize> = shape.extract()?;
    let axes: Vec<usize> = axes.extract()?;
    let x = complex_list(x)?;
    let nm = norm(py, norm_name)?;
    let (total, _half) = shape_len(py, &shape, &axes)?;
    let mut scratch = vec![Complex::ZERO; core::irfftn_scratch_len(&shape, &axes)];
    let mut out = vec![0.0; total];
    if let Some(s) = std_dev {
        let s = spread(s, x.len(), complex_list, one_complex)?;
        let mut u = vec![0.0; out.len()];
        core::irfftn_u(&x, &s, &shape, &axes, nm, &mut out, &mut u, &mut scratch)
            .map_err(|e| to_py(py, e))?;
        return pair(py, PyList::new(py, out)?, PyList::new(py, u)?);
    }
    core::irfftn(&x, &shape, &axes, nm, &mut out, &mut scratch).map_err(|e| to_py(py, e))?;
    Ok(PyList::new(py, out)?.into_any())
}

/// Transform axes in C storage order.
#[pyfunction]
#[pyo3(signature = (x, shape, kinds, norm_name="backward", *, std_dev=None))]
fn transform_axes<'py>(
    py: Python<'py>,
    x: &Bound<'py, PyAny>,
    shape: &Bound<'py, PyAny>,
    kinds: &Bound<'py, PyAny>,
    norm_name: &str,
    std_dev: Option<&Bound<'py, PyAny>>,
) -> PyResult<Bound<'py, PyAny>> {
    let kinds: Vec<String> = kinds.extract()?;
    let shape: Vec<usize> = shape.extract()?;
    let x = complex_list(x)?;
    let nm = norm(py, norm_name)?;
    shape_len(py, &shape, &[])?;
    let kinds: Vec<AxisKind> = kinds
        .iter()
        .map(|k| axis_kind(py, k))
        .collect::<PyResult<_>>()?;
    let mut scratch = vec![Complex::ZERO; core::transform_axes_scratch_len(&shape, &kinds)];
    let mut out = vec![Complex::ZERO; x.len()];
    if let Some(s) = std_dev {
        let s = spread(s, x.len(), complex_list, one_complex)?;
        let mut u = vec![ComplexVariance::ZERO; out.len()];
        core::transform_axes_u(&x, &s, &shape, &kinds, nm, &mut out, &mut u, &mut scratch)
            .map_err(|e| to_py(py, e))?;
        return pair(py, complex_out(py, &out)?, variance_out(py, &u)?);
    }
    core::transform_axes(&x, &shape, &kinds, nm, &mut out, &mut scratch)
        .map_err(|e| to_py(py, e))?;
    Ok(complex_out(py, &out)?.into_any())
}

/// Shift selected axes of complex samples.
#[pyfunction]
fn fftshift<'py>(
    py: Python<'py>,
    x: &Bound<'py, PyAny>,
    shape: &Bound<'py, PyAny>,
    axes: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyList>> {
    let shape: Vec<usize> = shape.extract()?;
    let axes: Vec<usize> = axes.extract()?;
    let mut out = complex_list(x)?;
    core::fftshift(&mut out, &shape, &axes).map_err(|e| to_py(py, e))?;
    complex_out(py, &out)
}

/// Shift selected axes of complex samples.
#[pyfunction]
fn ifftshift<'py>(
    py: Python<'py>,
    x: &Bound<'py, PyAny>,
    shape: &Bound<'py, PyAny>,
    axes: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyList>> {
    let shape: Vec<usize> = shape.extract()?;
    let axes: Vec<usize> = axes.extract()?;
    let mut out = complex_list(x)?;
    core::ifftshift(&mut out, &shape, &axes).map_err(|e| to_py(py, e))?;
    complex_out(py, &out)
}

/// Frequencies of the real half spectrum.
#[pyfunction]
#[pyo3(signature = (n, spacing=1.0))]
fn rfftfreq(py: Python<'_>, n: usize, spacing: f64) -> PyResult<Vec<f64>> {
    let mut out = vec![0.0; n / 2 + 1];
    core::rfftfreq(n, spacing, &mut out).map_err(|e| to_py(py, e))?;
    Ok(out)
}

/// Amplitude, phase and their standard uncertainties, in that order.
#[pyfunction]
fn polar(
    py: Python<'_>,
    value: &Bound<'_, PyAny>,
    variance: (f64, f64, f64),
) -> PyResult<(f64, f64, f64, f64)> {
    let (re, im, covariance) = variance;
    let out = core::polar(one_complex(value)?, ComplexVariance { re, im, covariance })
        .map_err(|e| to_py(py, e))?;
    Ok((
        out.amplitude,
        out.phase,
        out.amplitude_std_dev,
        out.phase_std_dev,
    ))
}

/// The Python module.
///
/// # Errors
///
/// Returns the Python error when a name cannot be added to the module.
#[pymodule]
pub fn ricemath_spectral_core_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("SpectralError", m.py().get_type::<SpectralError>())?;
    m.add(
        "SpectralOverflowError",
        m.py().get_type::<SpectralOverflowError>(),
    )?;
    m.add_function(wrap_pyfunction!(dft_direct, m)?)?;
    m.add_function(wrap_pyfunction!(fft_batch, m)?)?;
    m.add_function(wrap_pyfunction!(real_transform, m)?)?;
    m.add_function(wrap_pyfunction!(inverse_real_transform, m)?)?;
    m.add_function(wrap_pyfunction!(hartley, m)?)?;
    m.add_function(wrap_pyfunction!(inverse_hartley, m)?)?;
    m.add_function(wrap_pyfunction!(walsh_hadamard, m)?)?;
    m.add_function(wrap_pyfunction!(inverse_walsh_hadamard, m)?)?;
    m.add_function(wrap_pyfunction!(mdct, m)?)?;
    m.add_function(wrap_pyfunction!(imdct, m)?)?;
    m.add_function(wrap_pyfunction!(fftn, m)?)?;
    m.add_function(wrap_pyfunction!(rfftn, m)?)?;
    m.add_function(wrap_pyfunction!(irfftn, m)?)?;
    m.add_function(wrap_pyfunction!(transform_axes, m)?)?;
    m.add_function(wrap_pyfunction!(fftshift, m)?)?;
    m.add_function(wrap_pyfunction!(ifftshift, m)?)?;
    m.add_function(wrap_pyfunction!(rfftfreq, m)?)?;
    m.add_function(wrap_pyfunction!(polar, m)?)?;
    m.add_function(wrap_pyfunction!(fft, m)?)?;
    m.add_function(wrap_pyfunction!(rfft, m)?)?;
    m.add_function(wrap_pyfunction!(irfft, m)?)?;
    m.add_function(wrap_pyfunction!(next_fast_len, m)?)?;
    m.add_function(wrap_pyfunction!(fftfreq, m)?)?;
    Ok(())
}
