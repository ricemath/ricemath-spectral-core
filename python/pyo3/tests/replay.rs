//! Replays the public surface and the generated fixtures through the imported Python module.

use pyo3::prelude::*;
use pyo3::types::{PyComplex, PyDict, PyTuple};
use ricemath_spectral_core_pyo3::ricemath_spectral_core_pyo3 as module;

const FIXTURES: &str = include_str!("../../../tests/fixtures/values.tsv");

/// Import the module under its name, as a user does with `import`.
#[cfg(test)]
fn import(py: Python<'_>) -> PyResult<Bound<'_, PyModule>> {
    let m = pyo3::wrap_pymodule!(module)(py).into_bound(py);
    let modules = py.import("sys")?.getattr("modules")?;
    modules.set_item("ricemath_spectral_core_pyo3", &m)?;
    py.import("ricemath_spectral_core_pyo3")
}

#[cfg(test)]
fn floats(s: &str) -> Vec<f64> {
    s.split(',')
        .filter(|v| *v != "-")
        .map(|v| v.parse().unwrap())
        .collect()
}

#[cfg(test)]
fn complexes<'a>(py: Python<'a>, v: &[f64]) -> Vec<Bound<'a, PyComplex>> {
    v.chunks(2)
        .map(|c| PyComplex::from_doubles(py, c[0], c[1]))
        .collect()
}

#[cfg(test)]
fn flat(list: &Bound<'_, PyAny>) -> PyResult<Vec<f64>> {
    let mut out = Vec::new();
    for c in list.try_iter()? {
        let c = c?;
        out.push(c.getattr("real")?.extract()?);
        out.push(c.getattr("imag")?.extract()?);
    }
    Ok(out)
}

#[cfg(test)]
fn check(got: &[f64], want: &[f64], limit: f64, what: &str) {
    assert_eq!(got.len(), want.len(), "{what}: length");
    for (g, w) in got.iter().zip(want) {
        assert!(
            (g - w).abs() <= limit,
            "{what}: {g} against {w}, limit {limit}"
        );
    }
}

#[test]
fn public_surface() -> PyResult<()> {
    Python::attach(|py| {
        let m = import(py)?;
        for name in [
            "dft_direct",
            "fft",
            "rfft",
            "irfft",
            "next_fast_len",
            "fftfreq",
            "rfftfreq",
            "real_transform",
            "inverse_real_transform",
            "fftn",
            "rfftn",
            "irfftn",
            "transform_axes",
            "fft_batch",
            "fftshift",
            "ifftshift",
            "hartley",
            "inverse_hartley",
            "mdct",
            "imdct",
            "walsh_hadamard",
            "inverse_walsh_hadamard",
            "polar",
        ] {
            assert!(m.getattr(name)?.is_callable(), "{name} is callable");
        }
        for name in ["SpectralError", "SpectralOverflowError"] {
            assert!(
                m.getattr(name)?.is_instance_of::<pyo3::types::PyType>(),
                "{name}"
            );
        }
        let g = PyDict::new(py);
        g.set_item("m", &m)?;
        py.run(
            c"
v, u = m.fft([1, 2j, 3.5], 'forward', 'ortho', std_dev=0.5)
assert len(v) == 3 and len(u) == 3 and len(u[0]) == 3
assert m.rfft([1.0, 2.0, 3.0, 4.0]) == m.fft([1, 2, 3, 4])[:3]
r, ru = m.rfft([1.0, 2.0, 3.0, 4.0], std_dev=[0.1] * 4)
assert len(r) == 3 and len(ru) == 3
back = m.irfft(m.rfft([1.0, 2.0, 3.0, 4.0]), 4)
assert all(abs(a - b) < 1e-12 for a, b in zip(back, [1.0, 2.0, 3.0, 4.0]))
assert m.next_fast_len(13) >= 13
assert m.fftfreq(4, 1.0) == [0.0, 0.25, -0.5, -0.25]
assert issubclass(m.SpectralError, ValueError)
assert issubclass(m.SpectralOverflowError, m.SpectralError)
",
            Some(&g),
            None,
        )
    })
}

#[test]
fn fixtures_and_errors() -> PyResult<()> {
    Python::attach(|py| {
        let m = import(py)?;
        let (mut rows, eps) = (0, f64::EPSILON);
        for line in FIXTURES.lines().skip(2) {
            let c: Vec<&str> = line.split('\t').collect();
            let (args, want, scale) = (c[1], floats(c[3]), c[4].parse::<f64>().unwrap_or(1.0));
            match c[0] {
                "dft" => {
                    let a: Vec<&str> = args.split(';').collect();
                    let x = complexes(py, &floats(a[2]));
                    let got = m.getattr("fft")?.call1((x, a[0], a[1]))?;
                    check(&flat(&got)?, &want, 16.0 * eps * scale, line);
                }
                "rfft" => {
                    let got = m.getattr("rfft")?.call1((floats(args),))?;
                    check(&flat(&got)?, &want, 16.0 * eps * scale, line);
                }
                "dft_u" => {
                    let a: Vec<&str> = args.split(';').collect();
                    let sd = complexes(py, &floats(a[1]));
                    let x = vec![PyComplex::from_doubles(py, 1.0, 0.0); sd.len()];
                    let kw = PyDict::new(py);
                    kw.set_item("std_dev", sd)?;
                    let got = m.getattr("fft")?.call((x, a[0]), Some(&kw))?;
                    let var = got.cast::<PyTuple>()?.get_item(1)?;
                    let n = f64::from(u32::try_from(var.len()?).unwrap());
                    let back = if a[0] == "inverse" { n * n } else { 1.0 };
                    let mut flat_var = Vec::new();
                    for t in var.try_iter()? {
                        let t: Vec<f64> = t?.extract()?;
                        flat_var.extend(t.iter().map(|v| v * back));
                    }
                    check(&flat_var, &want, 16.0 * eps * scale, line);
                }
                "next_fast_len" => {
                    let n: usize = args.parse().unwrap();
                    let got: usize = m.getattr("next_fast_len")?.call1((n,))?.extract()?;
                    assert_eq!(got.to_string(), c[3], "{line}");
                }
                "fftfreq" => {
                    let a: Vec<&str> = args.split(';').collect();
                    let n: usize = a[0].parse().unwrap();
                    let got: Vec<f64> = m
                        .getattr("fftfreq")?
                        .call1((n, a[1].parse::<f64>().unwrap()))?
                        .extract()?;
                    let scale = want.iter().fold(1.0_f64, |a, b| a.max(b.abs()));
                    check(&got, &want, 4.0 * eps * scale, line);
                }
                _ => continue,
            }
            rows += 1;
        }
        assert!(rows > 150, "rows replayed: {rows}");

        // Invalid inputs keep the name of the argument.
        let g = PyDict::new(py);
        g.set_item("m", &m)?;
        py.run(
            c"
def name_of(f, *a, **k):
    try:
        f(*a, **k)
    except m.SpectralError as e:
        return e.name
    raise AssertionError('no error')
assert name_of(m.fft, [1, 2], 'sideways') == 'direction'
assert name_of(m.fft, [1, 2], 'forward', 'bogus') == 'norm'
assert name_of(m.fft, []) == 'x'
assert name_of(m.next_fast_len, 0) == 'n'
assert name_of(m.irfft, [1, 2, 3], 8) == 'x'
assert name_of(m.fft, [1, 2], std_dev=-1.0) == 'std_dev'
",
            Some(&g),
            None,
        )
    })
}

#[test]
fn fresh_points_and_error_matrix() -> PyResult<()> {
    let fresh = include_str!("../../../tests/sverif/generated/fresh_points.tsv");
    Python::attach(|py| {
        let m = import(py)?;
        let mut counts = [0; 2];
        for line in fresh.lines().skip(2) {
            let c: Vec<&str> = line.split('\t').collect();
            let args: Vec<&str> = c[1].split(';').collect();
            let got = match c[0] {
                "dft" => {
                    counts[0] += 1;
                    m.getattr("fft")?
                        .call1((complexes(py, &floats(args[2])), args[0], args[1]))?
                }
                "rfft" => {
                    counts[1] += 1;
                    m.getattr("rfft")?.call1((floats(args[0]),))?
                }
                _ => continue,
            };
            let scale: f64 = c[4].parse().unwrap();
            check(
                &flat(&got)?,
                &floats(c[2]),
                16.0 * f64::EPSILON * scale,
                line,
            );
        }
        assert!(counts.iter().all(|n| *n >= 10));
        let globals = PyDict::new(py);
        globals.set_item("m", &m)?;
        globals.set_item("size_max", usize::MAX)?;
        py.run(
            c"
for call, cls, name in [
    (lambda: m.fft([complex('nan')]), m.SpectralError, 'x'),
    (lambda: m.fft([]), m.SpectralError, 'x'),
    (lambda: m.irfft([1], 4), m.SpectralError, 'x'),
    (lambda: m.next_fast_len(size_max), m.SpectralOverflowError, 'next_fast_len'),
]:
    try:
        call()
    except m.SpectralError as error:
        assert type(error) is cls, (type(error), cls)
        assert error.name == name, (error.name, name)
    else:
        raise AssertionError('missing error')
",
            Some(&globals),
            None,
        )
    })
}

/// Replays independent definitions through every newly registered family.
#[test]
fn all_families_replay_and_nonzero_uncertainties() -> PyResult<()> {
    Python::attach(|py| {
        let globals = PyDict::new(py);
        globals.set_item("m", import(py)?)?;
        globals.set_item(
            "fresh",
            include_str!("../../../tests/sverif/generated/fresh_points.tsv"),
        )?;
        globals.set_item("trig", include_str!("../../../tests/fixtures/trig.tsv"))?;
        globals.set_item("eps", f64::EPSILON)?;
        let script = std::ffi::CString::new(include_str!("families.py"))
            .map_err(|error| pyo3::exceptions::PyValueError::new_err(error.to_string()))?;
        py.run(&script, Some(&globals), None)
    })
}
