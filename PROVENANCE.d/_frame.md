# Provenance

The code is written new from the mathematics. No upstream code is ported.

## Methods

Cooley and Tukey 1965, Bluestein 1970 and Makhoul 1980, as recalled (`read: none`). numpy and scipy (BSD-3-Clause): documentation of the conventions. pocketfft (BSD-3-Clause) may be read.

`read: none` means that no text of the source was read for the seed.

## Not permitted

FFTW, ducc0, NFFT3 and every other GPL or LGPL code: do not read, run or copy it.

## Tools

| Tool | Licence | Use |
|---|---|---|
| Python standard library | PSF-2.0 | the fixture generator and the gate checks |
| pyo3 (MIT OR Apache-2.0) | MIT OR Apache-2.0 | the PyO3 binding in python/pyo3 (own workspace, not published) |
| mpmath | BSD-3-Clause | called by the fixture generator |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-23 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
<!-- parts -->

| Microsoft Excel C API reference (public documentation on Microsoft Learn) | public documentation | Used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04. |
