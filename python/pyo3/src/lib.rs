//! `PyO3` binding of `ricemath-spectral-core`.
//!
//! The module `ricemath_spectral_core_pyo3` has the Rust names `fft`, `rfft`, `irfft`,
//! `next_fast_len` and `fftfreq`. A complex number is a Python `complex`. Give `std_dev` to get
//! the pair `(values, uncertainties)`. An error is `SpectralError` (a `ValueError`) with the
//! attribute `name`: the name of the argument. A result that does not fit is
//! `SpectralOverflowError`.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyComplex, PyList, PyTuple};
use ricemath_spectral_core as core;
use ricemath_spectral_core::{Complex, ComplexVariance, Direction, Norm};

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
#[pyo3(signature = (x, n, norm_name="backward"))]
fn irfft(py: Python<'_>, x: &Bound<'_, PyAny>, n: usize, norm_name: &str) -> PyResult<Vec<f64>> {
    let nm = norm(py, norm_name)?;
    let x = complex_list(x)?;
    let mut out = vec![0.0; n];
    let mut scratch = vec![Complex::ZERO; core::fft_scratch_len(n)];
    core::irfft(&x, nm, &mut out, &mut scratch).map_err(|e| to_py(py, e))?;
    Ok(out)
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
    m.add_function(wrap_pyfunction!(fft, m)?)?;
    m.add_function(wrap_pyfunction!(rfft, m)?)?;
    m.add_function(wrap_pyfunction!(irfft, m)?)?;
    m.add_function(wrap_pyfunction!(next_fast_len, m)?)?;
    m.add_function(wrap_pyfunction!(fftfreq, m)?)?;
    Ok(())
}
