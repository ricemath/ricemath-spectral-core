# pyrmathspectralcore

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-core/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-core/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-core/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-core/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-core/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-core/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-core/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-core/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-core/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-core/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-core/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-core/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-core/blob/main/vb/README.md)

Fourier, cosine and sine transforms for Python, with exact output uncertainties. It follows the numpy conventions. It has no dependency: it calls the C library of `ricemath-spectral-core` with `ctypes`. Python 3.10 or later. Licence: MIT OR Apache-2.0.

## Install

Install the release from PyPI:

```bash
pip install pyrmathspectralcore
```

The release on PyPI can have fewer functions than this page.

### Build from the source

Run these steps in order from the root of a fresh clone of this repository. The folder `python/pyrmathspectralcore/_lib/` is not in git, so step 2 creates it.

1. Build the C library:

   ```bash
   cargo build --release --manifest-path capi/Cargo.toml
   ```

2. Copy the C library into the package, and the licence file `NOTICE` next to the package (use `.dylib` on macOS or `.dll` on Windows):

   ```bash
   mkdir -p python/pyrmathspectralcore/_lib
   cp target/release/libricemath_spectral_core_capi.so python/pyrmathspectralcore/_lib/
   cp NOTICE python/
   ```

3. Build the wheel:

   ```bash
   cd python
   python -m build
   ```

   Or run `pip install .` in `python/` instead.

In a checkout, the package also finds `target/release`. Set `PYRMATHSPECTRALCORE_LIB` to use another file.

## Example

```python
import pyrmathspectralcore as sc

value, variance = sc.fft([1, 2, 3, 4], std_dev=0.5)
print([round(abs(v), 4) for v in value])  # [10.0, 2.8284, 2.0, 2.8284]
print(variance[0])                        # (1.0, 1.0, 0.0)
```

`std_dev` is one standard uncertainty for each sample, or one for all samples, in the unit of the samples. For complex samples a `complex` gives one value for the real part and one for the imaginary part; a real number gives the same value for both. The errors of two samples are independent. With `std_dev` a function returns `(value, uncertainty)`. For a complex output the uncertainty of each output is `(var Re y, var Im y, covariance)`. For a real output it is the standard uncertainty. For a linear transform these numbers are exact. The value part has the same bits as the call without `std_dev`.

## Errors

A bad input raises `SpectralError`. It is a `ValueError`. Its fields are `kind` (`invalid-input`, `length`, `overflow`, `null-pointer` or `internal`), `name` (the argument) and `reason`. `SpectralOverflowError` is also an `OverflowError`.

```python
try:
    sc.fft([1, 2], std_dev=[-1.0])
except sc.SpectralError as e:
    print(e.kind, e.name, e.reason)  # invalid-input std_dev must be finite and not negative
```

## Functions

Names and keyword names are the Rust names. Choices are strings: `direction` is `"forward"` or `"inverse"`; `norm` is `"backward"`, `"ortho"` or `"forward"`; `kind` is `"dct1"` to `"dct8"` or `"dst1"` to `"dst8"`; `order` is `"natural"` or `"sequency"`. Each function has a docstring with units and an example.

- `dft_direct(x, direction, norm, *, std_dev)`: the direct sum, any length.
- `fft(x, direction, norm, *, std_dev)`: complex transform, any length.
- `rfft(x, norm, *, std_dev)` and `irfft(x, norm, n, *, std_dev)`: real transforms.
- `real_transform(x, kind, norm, *, std_dev)` and `inverse_real_transform(x, kind, norm)`: DCT and DST.
- `rfftn(x, shape, axes, norm, *, std_dev)` and `irfftn(x, shape, axes, norm, *, std_dev)`: real transforms of an N-d array. `irfftn` takes the shape of the real result. Example: `rfftn([1, 2, 3, 4], [2, 2], [0, 1])` gives `[(10+0j), (-2+0j), (-4+0j), 0j]`.
- `hartley(x, norm, *, std_dev)` and `inverse_hartley(x, norm)`: Hartley transform. `hartley([1, 2, 3, 4])` gives `[10.0, -4.0, -2.0, 0.0]`.
- `mdct(x, window)` and `imdct(x, window)`: MDCT of a block of `2N` samples and its inverse.
- `walsh_hadamard(x, order, norm)` and `inverse_walsh_hadamard(x, order, norm)`: the length is a power of two. `walsh_hadamard([1, 2, 3, 4])` gives `[10.0, -2.0, -4.0, 0.0]`.
- `fftn(x, shape, axes, direction, norm, *, std_dev)`: N-d array in C order, some axes.
- `transform_axes(x, shape, kinds, norm, *, std_dev)`: a different transform on each axis (`"none"`, `"fft"`, `"ifft"` or a real kind).
- `fft_batch(x, offsets, direction, norm, *, std_dev)`: rows of unequal length.
- `fftfreq(n, spacing)`, `rfftfreq(n, spacing)`: frequencies, in 1 / (unit of `spacing`).
- `fftshift(x, shape, axes)`, `ifftshift(x, shape, axes)`: return a new list.
- `next_fast_len(n)` and its iterator `iter_fast_len(start, stop)`: lengths that are products of 2, 3 and 5.
- `polar(value, variance)`: amplitude and phase with standard uncertainties (first derivative). It raises an error for a value that is zero within its uncertainty.

Float route: only `float64` is wrapped. The ctypes types are C64, Var64 and Polar64, and no function has an `f32` selector, so a Python float is a C double. Float32 is checked by the Rust and Go tests. Caller output buffers are not exposed: every wrapper allocates its own output, so a short-buffer error cannot occur from Python. The functions are safe to call from several threads.

## Release notes

- 0.1.0: first version. It has every function of the C library. See [CHANGELOG.md](https://github.com/ricemath/ricemath-spectral-core/blob/main/CHANGELOG.md).

## Technical notes

### Tests

Build the C library with `cargo build --offline --locked --release --manifest-path capi/Cargo.toml`.
Run `bash python/test.sh` from the repository root. The tests replay the fixtures and call from four threads.
Run `bash tools/gate.sh` for all checks. No check installs a package from the network.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Error codes

The ctypes boundary maps C codes 1 and 2 to `SpectralError` with kind
`invalid-input` and `length`. Code 3 gives `SpectralOverflowError` with
kind `overflow`. Each exception carries `kind` and `name`.
Code 4 reports a null pointer; code 5 reports an internal failure.
The public functions allocate output buffers. Short and null output
pointers are available only at the ctypes boundary.

## PyO3 transform families

The optional `python/pyo3/` package calls Rust directly. It uses f64.
It exports `dft_direct`, `fft`, `rfft`, `irfft`, `real_transform`,
`inverse_real_transform`, `fftn`, `rfftn`, `irfftn`, `transform_axes`,
`fft_batch`, `fftshift`, `ifftshift`, `hartley`, `inverse_hartley`,
`walsh_hadamard`, `inverse_walsh_hadamard`, `mdct`, `imdct`, `fftfreq`,
`rfftfreq`, `next_fast_len` and `polar`.
The keyword names for direction and norm are `direction_name` and `norm_name`.
A real kind is a string from `dct1` to `dct8` or `dst1` to `dst8`.
Mixed kinds also accept `none`, `fft` and `ifft`.
Walsh order is `natural` or `sequency` through `order_name`.

Give `std_dev` to a forward measured transform or a real Fourier inverse.
The result is `(values, uncertainties)`. A complex uncertainty is
`(real_variance, imaginary_variance, covariance)`.
A real uncertainty is a standard deviation.
Each input sample is independent of the other samples.
`polar(value, (real_variance, imaginary_variance, covariance))` returns
`(amplitude, phase, amplitude_std_dev, phase_std_dev)`.
It uses first-order derivatives. Phase is in radians.

Invalid input and length errors raise `SpectralError`, a `ValueError`.
The `name` attribute identifies the argument.
Overflow raises `SpectralOverflowError`, a subclass of `SpectralError`.
Its `name` identifies the function. Both classes preserve the Rust error text.
Scratch queries and `iter_fast_len` are not Python transform families.
The PyO3 package allocates its own scratch and does not expose these helpers.

```python
import ricemath_spectral_core_pyo3 as spectral

values, spread = spectral.real_transform([1., 2., 3.], 'dct2', std_dev=0.1)
back = spectral.irfftn(spectral.rfftn([1., 2., 3., 4.], [2, 2], [0, 1]),
                      [2, 2], [0, 1])
```
