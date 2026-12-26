# Excel XLL add-in

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-core/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-core/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-core/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-core/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-core/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-core/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-spectral-core/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-core/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-core/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/under-construction.md#vb)


The XLL is an Excel add-in for 64-bit Excel for Windows. It gives you the functions `SPECTRALCORE.<ID>` in a worksheet. They compute FFTs, real transforms (cosine and sine), transforms along some axes, batches of rows of unequal length, and the exact variance of each result. The XLL calls the same C library as every other language of this project, so the bits of each result are the same.

The XLL is not signed and it is not published. Use it on Windows desktop only. The Office.js add-in ([docs/excel.md](excel.md)) works in the web, on Mac and on Windows. The XLL has no web server and it is faster on large sheets. Both add-ins use the same names `SPECTRALCORE.<ID>`: load only one of them.

## Install

These steps are for the owner of the computer.

1. Copy `ricemath_spectralcore.xll` to a trusted folder.
2. The XLL is never signed (owner decision D55). If you downloaded the file, right-click it, choose Properties, tick Unblock and choose OK. Do this before you add it.
3. In Excel, choose File > Options > Add-ins. In the box Manage, choose Excel Add-ins and choose Go. Choose Browse, pick the XLL file and choose OK.
4. Windows SmartScreen or Excel can show a warning that the add-in is not signed. This is normal for this file. Continue only when you trust the source of the file.

The build has no signing step and no certificate placeholder.

## Quick start

Type these in a worksheet. The first call gives amplitude, its standard deviation, phase and its standard deviation. The last call has a zero value: the phase is not defined and the cell shows `#NUM!`.

<!-- expected output of the XLL harness example -->

```text
=SPECTRALCORE.POLAR({3,4},{0.25,0.5,0.125}) -> 5,0.728010988928,0.927295218002,0.0938083151965
=SPECTRALCORE.NEXT_FAST_LEN(13) -> 15
=SPECTRALCORE.RFFT({1;2;3;4},0) -> 10,0;-2,2;-2,0
=SPECTRALCORE.POLAR({0,0},{0,0,0}) -> #NUM!
```

The harness `excel-xll/tests/harness.c` runs these calls through the XLL and compares the lines with this block. A result has 12 significant digits here. Excel shows its own number of digits.

## Functions

Each function takes cell ranges and whole numbers. A complex sample is one row of two cells (re, im). A result with a variance has five columns: re, im, var re, var im, covariance. Direction: 0 forward, 1 inverse. Norm: 0 backward, 1 ortho, 2 forward. Kind of real transform: 0 to 3 are DCT I to IV, 4 to 7 are DST I to IV. The C function is `rm_spectralcore_<name>` (see [c-api.md](c-api.md)).

| Excel name | Arguments | C function |
|---|---|---|
| `SPECTRALCORE.POLAR` | `value,variance` | `rm_spectralcore_polar` |
| `SPECTRALCORE.DFT_DIRECT` | `x,direction,norm` | `rm_spectralcore_dft_direct` |
| `SPECTRALCORE.DFT_DIRECT_U` | `x,std_dev,direction,norm` | `rm_spectralcore_dft_direct_u` |
| `SPECTRALCORE.FFT_SCRATCH_LEN` | `n` | `rm_spectralcore_fft_scratch_len` |
| `SPECTRALCORE.NEXT_FAST_LEN` | `n` | `rm_spectralcore_next_fast_len` |
| `SPECTRALCORE.FFT` | `x,direction,norm` | `rm_spectralcore_fft` |
| `SPECTRALCORE.FFT_U` | `x,std_dev,direction,norm` | `rm_spectralcore_fft_u` |
| `SPECTRALCORE.RFFT` | `x,norm` | `rm_spectralcore_rfft` |
| `SPECTRALCORE.RFFT_U` | `x,std_dev,norm` | `rm_spectralcore_rfft_u` |
| `SPECTRALCORE.IRFFT` | `x,norm` | `rm_spectralcore_irfft` |
| `SPECTRALCORE.IRFFT_U` | `x,std_dev,norm` | `rm_spectralcore_irfft_u` |
| `SPECTRALCORE.FFTN_SCRATCH_LEN` | `shape,axes` | `rm_spectralcore_fftn_scratch_len` |
| `SPECTRALCORE.FFTN` | `x,shape,axes,direction,norm` | `rm_spectralcore_fftn` |
| `SPECTRALCORE.FFTN_U` | `x,std_dev,shape,axes,direction_norm` | `rm_spectralcore_fftn_u` |
| `SPECTRALCORE.FFTFREQ` | `n,spacing` | `rm_spectralcore_fftfreq` |
| `SPECTRALCORE.RFFTFREQ` | `n,spacing` | `rm_spectralcore_rfftfreq` |
| `SPECTRALCORE.FFTSHIFT` | `x,shape,axes` | `rm_spectralcore_fftshift` |
| `SPECTRALCORE.IFFTSHIFT` | `x,shape,axes` | `rm_spectralcore_ifftshift` |
| `SPECTRALCORE.REAL_SCRATCH_LEN` | `n,kind` | `rm_spectralcore_real_scratch_len` |
| `SPECTRALCORE.REAL_TRANSFORM` | `x,kind,norm` | `rm_spectralcore_real_transform` |
| `SPECTRALCORE.INVERSE_REAL_TRANSFORM` | `x,kind,norm` | `rm_spectralcore_inverse_real_transform` |
| `SPECTRALCORE.REAL_TRANSFORM_U` | `x,std_dev,kind,norm` | `rm_spectralcore_real_transform_u` |
| `SPECTRALCORE.TRANSFORM_AXES_SCRATCH_LEN` | `shape,kinds` | `rm_spectralcore_transform_axes_scratch_len` |
| `SPECTRALCORE.TRANSFORM_AXES` | `x,shape,kinds,norm` | `rm_spectralcore_transform_axes` |
| `SPECTRALCORE.TRANSFORM_AXES_U` | `x,std_dev,shape,kinds,norm` | `rm_spectralcore_transform_axes_u` |
| `SPECTRALCORE.FFT_BATCH_SCRATCH_LEN` | `offsets` | `rm_spectralcore_fft_batch_scratch_len` |
| `SPECTRALCORE.FFT_BATCH` | `x,offsets,direction,norm` | `rm_spectralcore_fft_batch` |
| `SPECTRALCORE.FFT_BATCH_U` | `x,std_dev,offsets,direction,norm` | `rm_spectralcore_fft_batch_u` |
| `SPECTRALCORE.RFFTN` | `x,shape,axes,norm` | `rm_spectralcore_rfftn` |
| `SPECTRALCORE.RFFTN_U` | `x,std_dev,shape,axes,norm` | `rm_spectralcore_rfftn_u` |
| `SPECTRALCORE.IRFFTN` | `x,shape,axes,norm` | `rm_spectralcore_irfftn` |
| `SPECTRALCORE.IRFFTN_U` | `x,std_dev,shape,axes,norm` | `rm_spectralcore_irfftn_u` |
| `SPECTRALCORE.HARTLEY` | `x,norm` | `rm_spectralcore_hartley` |
| `SPECTRALCORE.INVERSE_HARTLEY` | `x,norm` | `rm_spectralcore_inverse_hartley` |
| `SPECTRALCORE.HARTLEY_U` | `x,std_dev,norm` | `rm_spectralcore_hartley_u` |
| `SPECTRALCORE.MDCT` | `x,window` | `rm_spectralcore_mdct` |
| `SPECTRALCORE.IMDCT` | `x,window` | `rm_spectralcore_imdct` |
| `SPECTRALCORE.WALSH_HADAMARD` | `x,order,norm` | `rm_spectralcore_walsh_hadamard` |
| `SPECTRALCORE.INVERSE_WALSH_HADAMARD` | `x,order,norm` | `rm_spectralcore_inverse_walsh_hadamard` |

### `SPECTRALCORE.POLAR`

**In plain words:** Amplitude, its std dev, phase and its std dev (phase in radian) of a complex value. value: 2 cells (re, im). variance: 3 cells (var re, var im, covariance).

**Call:** `=SPECTRALCORE.POLAR(value,variance)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `variance` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.POLAR(value,variance)`.

**Method:** the XLL calls `rm_spectralcore_polar` and copies the result to cells.

### `SPECTRALCORE.DFT_DIRECT`

**In plain words:** Direct DFT of complex samples (n rows of re, im). direction: 0 forward, 1 inverse. norm: 0 backward, 1 ortho, 2 forward.

**Call:** `=SPECTRALCORE.DFT_DIRECT(x,direction,norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `direction` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `norm` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.DFT_DIRECT(x,direction,norm)`.

**Method:** the XLL calls `rm_spectralcore_dft_direct` and copies the result to cells.

### `SPECTRALCORE.DFT_DIRECT_U`

**In plain words:** Direct DFT with exact variances: n rows of re, im, var re, var im, covariance. std_dev: 1 cell for all values, or 2 cells for each sample (same units as x).

**Call:** `=SPECTRALCORE.DFT_DIRECT_U(x,std_dev,direction,norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `std_dev` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `direction` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `norm` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.DFT_DIRECT_U(x,std_dev,direction,norm)`.

**Method:** the XLL calls `rm_spectralcore_dft_direct_u` and copies the result to cells.

### `SPECTRALCORE.FFT_SCRATCH_LEN`

**In plain words:** Number of complex values of scratch space that an FFT of n samples needs.

**Call:** `=SPECTRALCORE.FFT_SCRATCH_LEN(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.FFT_SCRATCH_LEN(n)`.

**Method:** the XLL calls `rm_spectralcore_fft_scratch_len` and copies the result to cells.

### `SPECTRALCORE.NEXT_FAST_LEN`

**In plain words:** Smallest length of at least n that the FFT handles fast (n up to 2^53).

**Call:** `=SPECTRALCORE.NEXT_FAST_LEN(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.NEXT_FAST_LEN(n)`.

**Method:** the XLL calls `rm_spectralcore_next_fast_len` and copies the result to cells.

### `SPECTRALCORE.FFT`

**In plain words:** FFT of complex samples (n rows of re, im). direction: 0 forward, 1 inverse. norm: 0 backward, 1 ortho, 2 forward.

**Call:** `=SPECTRALCORE.FFT(x,direction,norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `direction` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `norm` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.FFT(x,direction,norm)`.

**Method:** the XLL calls `rm_spectralcore_fft` and copies the result to cells.

### `SPECTRALCORE.FFT_U`

**In plain words:** FFT with exact variances: n rows of re, im, var re, var im, covariance. std_dev: 1 cell for all values, or 2 cells for each sample (same units as x).

**Call:** `=SPECTRALCORE.FFT_U(x,std_dev,direction,norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `std_dev` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `direction` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `norm` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.FFT_U(x,std_dev,direction,norm)`.

**Method:** the XLL calls `rm_spectralcore_fft_u` and copies the result to cells.

### `SPECTRALCORE.RFFT`

**In plain words:** FFT of n real samples: n/2+1 rows of re, im. norm: 0 backward, 1 ortho, 2 forward.

**Call:** `=SPECTRALCORE.RFFT(x,norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `norm` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.RFFT(x,norm)`.

**Method:** the XLL calls `rm_spectralcore_rfft` and copies the result to cells.

### `SPECTRALCORE.RFFT_U`

**In plain words:** FFT of real samples with exact variances: n/2+1 rows of re, im, var re, var im, covariance. std_dev: 1 cell for all samples, or 1 cell for each sample (same units as x).

**Call:** `=SPECTRALCORE.RFFT_U(x,std_dev,norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `std_dev` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `norm` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.RFFT_U(x,std_dev,norm)`.

**Method:** the XLL calls `rm_spectralcore_rfft_u` and copies the result to cells.

### `SPECTRALCORE.IRFFT`

**In plain words:** Inverse FFT of n/2+1 bins (rows of re, im) to n real samples (n even). norm: 0 backward, 1 ortho, 2 forward.

**Call:** `=SPECTRALCORE.IRFFT(x,norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `norm` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.IRFFT(x,norm)`.

**Method:** the XLL calls `rm_spectralcore_irfft` and copies the result to cells.

### `SPECTRALCORE.IRFFT_U`

**In plain words:** Inverse real FFT with uncertainty: n rows of sample and std dev (n even). std_dev: 1 cell for all bins, or 2 cells for each bin (same units as x).

**Call:** `=SPECTRALCORE.IRFFT_U(x,std_dev,norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `std_dev` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `norm` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.IRFFT_U(x,std_dev,norm)`.

**Method:** the XLL calls `rm_spectralcore_irfft_u` and copies the result to cells.

### `SPECTRALCORE.FFTN_SCRATCH_LEN`

**In plain words:** Number of complex values of scratch space that FFTN needs. shape: sizes; axes: axis numbers.

**Call:** `=SPECTRALCORE.FFTN_SCRATCH_LEN(shape,axes)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `axes` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.FFTN_SCRATCH_LEN(shape,axes)`.

**Method:** the XLL calls `rm_spectralcore_fftn_scratch_len` and copies the result to cells.

### `SPECTRALCORE.FFTN`

**In plain words:** FFT along some axes of an array (row-major, n rows of re, im). shape: size of each axis. axes: the axes to transform. direction: 0 forward, 1 inverse. norm: 0 backward, 1 ortho, 2 forward.

**Call:** `=SPECTRALCORE.FFTN(x,shape,axes,direction,norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `shape` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `axes` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `direction` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `norm` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.FFTN(x,shape,axes,direction,norm)`.

**Method:** the XLL calls `rm_spectralcore_fftn` and copies the result to cells.

### `SPECTRALCORE.FFTN_U`

**In plain words:** FFTN with exact variances: n rows of re, im, var re, var im, covariance. direction_norm: 2 cells (direction, norm). std_dev: 1 cell for all, or 2 cells for each sample.

**Call:** `=SPECTRALCORE.FFTN_U(x,std_dev,shape,axes,direction_norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `std_dev` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `shape` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `axes` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `direction_norm` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.FFTN_U(x,std_dev,shape,axes,direction_norm)`.

**Method:** the XLL calls `rm_spectralcore_fftn_u` and copies the result to cells.

### `SPECTRALCORE.FFTFREQ`

**In plain words:** Frequencies of an FFT of n samples with the given sample spacing (in the unit of time): n rows.

**Call:** `=SPECTRALCORE.FFTFREQ(n,spacing)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `spacing` | range or number | unit of time | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.FFTFREQ(n,spacing)`.

**Method:** the XLL calls `rm_spectralcore_fftfreq` and copies the result to cells.

### `SPECTRALCORE.RFFTFREQ`

**In plain words:** Frequencies of an FFT of n real samples with the given sample spacing: n/2+1 rows.

**Call:** `=SPECTRALCORE.RFFTFREQ(n,spacing)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `spacing` | range or number | unit of time | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.RFFTFREQ(n,spacing)`.

**Method:** the XLL calls `rm_spectralcore_rfftfreq` and copies the result to cells.

### `SPECTRALCORE.FFTSHIFT`

**In plain words:** Moves the zero frequency to the centre along the axes. x: n rows of re, im. shape: sizes of the axes.

**Call:** `=SPECTRALCORE.FFTSHIFT(x,shape,axes)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `shape` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `axes` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.FFTSHIFT(x,shape,axes)`.

**Method:** the XLL calls `rm_spectralcore_fftshift` and copies the result to cells.

### `SPECTRALCORE.IFFTSHIFT`

**In plain words:** Undoes FFTSHIFT along the axes. x: n rows of re, im. shape: sizes of the axes.

**Call:** `=SPECTRALCORE.IFFTSHIFT(x,shape,axes)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `shape` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `axes` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.IFFTSHIFT(x,shape,axes)`.

**Method:** the XLL calls `rm_spectralcore_ifftshift` and copies the result to cells.

### `SPECTRALCORE.REAL_SCRATCH_LEN`

**In plain words:** Number of complex values of scratch space for a real transform of n samples. kind: 0 to 3 DCT 1 to 4, 4 to 7 DST 1 to 4.

**Call:** `=SPECTRALCORE.REAL_SCRATCH_LEN(n,kind)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `kind` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.REAL_SCRATCH_LEN(n,kind)`.

**Method:** the XLL calls `rm_spectralcore_real_scratch_len` and copies the result to cells.

### `SPECTRALCORE.REAL_TRANSFORM`

**In plain words:** Cosine or sine transform of n real samples. kind: 0 to 3 DCT 1 to 4, 4 to 7 DST 1 to 4. norm: 0 backward, 1 ortho, 2 forward.

**Call:** `=SPECTRALCORE.REAL_TRANSFORM(x,kind,norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `kind` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `norm` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.REAL_TRANSFORM(x,kind,norm)`.

**Method:** the XLL calls `rm_spectralcore_real_transform` and copies the result to cells.

### `SPECTRALCORE.INVERSE_REAL_TRANSFORM`

**In plain words:** Inverse of REAL_TRANSFORM for the same kind and norm. kind: 0 to 3 DCT 1 to 4, 4 to 7 DST 1 to 4.

**Call:** `=SPECTRALCORE.INVERSE_REAL_TRANSFORM(x,kind,norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `kind` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `norm` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.INVERSE_REAL_TRANSFORM(x,kind,norm)`.

**Method:** the XLL calls `rm_spectralcore_inverse_real_transform` and copies the result to cells.

### `SPECTRALCORE.REAL_TRANSFORM_U`

**In plain words:** REAL_TRANSFORM with uncertainty: n rows of value and std dev. std_dev: 1 cell for all samples, or 1 cell for each sample (same units as x).

**Call:** `=SPECTRALCORE.REAL_TRANSFORM_U(x,std_dev,kind,norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `std_dev` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `kind` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `norm` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.REAL_TRANSFORM_U(x,std_dev,kind,norm)`.

**Method:** the XLL calls `rm_spectralcore_real_transform_u` and copies the result to cells.

### `SPECTRALCORE.TRANSFORM_AXES_SCRATCH_LEN`

**In plain words:** Number of complex values of scratch space for TRANSFORM_AXES. kinds: one item for each axis: 0 none, 1 forward FFT, 2 inverse FFT, 3 plus a real kind (0 to 7).

**Call:** `=SPECTRALCORE.TRANSFORM_AXES_SCRATCH_LEN(shape,kinds)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `kinds` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.TRANSFORM_AXES_SCRATCH_LEN(shape,kinds)`.

**Method:** the XLL calls `rm_spectralcore_transform_axes_scratch_len` and copies the result to cells.

### `SPECTRALCORE.TRANSFORM_AXES`

**In plain words:** A different transform on each axis (n rows of re, im). kinds: 0 none, 1 forward FFT, 2 inverse FFT, 3 plus a real kind (0 to 7). norm: 0 backward, 1 ortho, 2 forward.

**Call:** `=SPECTRALCORE.TRANSFORM_AXES(x,shape,kinds,norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `shape` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `kinds` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `norm` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.TRANSFORM_AXES(x,shape,kinds,norm)`.

**Method:** the XLL calls `rm_spectralcore_transform_axes` and copies the result to cells.

### `SPECTRALCORE.TRANSFORM_AXES_U`

**In plain words:** TRANSFORM_AXES with exact variances: n rows of re, im, var re, var im, covariance. std_dev: 1 cell for all, or 2 cells for each sample (same units as x).

**Call:** `=SPECTRALCORE.TRANSFORM_AXES_U(x,std_dev,shape,kinds,norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `std_dev` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `shape` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `kinds` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `norm` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.TRANSFORM_AXES_U(x,std_dev,shape,kinds,norm)`.

**Method:** the XLL calls `rm_spectralcore_transform_axes_u` and copies the result to cells.

### `SPECTRALCORE.FFT_BATCH_SCRATCH_LEN`

**In plain words:** Number of complex values of scratch space for FFT_BATCH. offsets: start of each row, then the end.

**Call:** `=SPECTRALCORE.FFT_BATCH_SCRATCH_LEN(offsets)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `offsets` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.FFT_BATCH_SCRATCH_LEN(offsets)`.

**Method:** the XLL calls `rm_spectralcore_fft_batch_scratch_len` and copies the result to cells.

### `SPECTRALCORE.FFT_BATCH`

**In plain words:** FFT of each row of unequal length (n rows of re, im). offsets: start of each row, then n. direction: 0 forward, 1 inverse. norm: 0 backward, 1 ortho, 2 forward.

**Call:** `=SPECTRALCORE.FFT_BATCH(x,offsets,direction,norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `offsets` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `direction` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `norm` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.FFT_BATCH(x,offsets,direction,norm)`.

**Method:** the XLL calls `rm_spectralcore_fft_batch` and copies the result to cells.

### `SPECTRALCORE.FFT_BATCH_U`

**In plain words:** FFT_BATCH with exact variances: n rows of re, im, var re, var im, covariance. std_dev: 1 cell for all, or 2 cells for each sample (same units as x).

**Call:** `=SPECTRALCORE.FFT_BATCH_U(x,std_dev,offsets,direction,norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `std_dev` | range or number | same as the input samples | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `offsets` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `direction` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `norm` | whole number or range of whole numbers | none | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input (a bad length, a bad kind, a negative std dev, a whole number above 2^53). | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** see Quick start for `POLAR`, `NEXT_FAST_LEN` and `RFFT`. Other calls follow the same form: `=SPECTRALCORE.FFT_BATCH_U(x,std_dev,offsets,direction,norm)`.

**Method:** the XLL calls `rm_spectralcore_fft_batch_u` and copies the result to cells.

### `SPECTRALCORE.RFFTN`

**In plain words:** FFT of real samples along chosen axes of a row-major array. The result is rows of re, im of the half spectrum; the last chosen axis keeps n/2+1 values. norm: 0 backward, 1 ortho, 2 forward.

**Call:** `=SPECTRALCORE.RFFTN(x,shape,axes,norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `shape` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `axes` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `norm` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input: `shape` or `axes` do not fit `x`, `x` is not finite, or `norm` is not 0 to 2. | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** `=SPECTRALCORE.RFFTN(x,shape,axes,norm)` with the arguments in cells. The harness in `excel-xll/tests/replay.c` replays the shared fixtures for this function and checks the result against the Rust result.

**Method:** the XLL calls `rm_spectralcore_rfftn` and copies the result to cells.

### `SPECTRALCORE.RFFTN_U`

**In plain words:** RFFTN with exact variances. The result is rows of re, im, var re, var im, covariance. `std_dev` is one cell for all samples or one cell for each sample, in the unit of `x`.

**Call:** `=SPECTRALCORE.RFFTN_U(x,std_dev,shape,axes,norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `std_dev` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `shape` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `axes` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `norm` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input: `std_dev` is negative or has a wrong length, or an RFFTN error applies. | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** `=SPECTRALCORE.RFFTN_U(x,std_dev,shape,axes,norm)` with the arguments in cells. The harness in `excel-xll/tests/replay.c` replays the shared fixtures for this function and checks the result against the Rust result.

**Method:** the XLL calls `rm_spectralcore_rfftn_u` and copies the result to cells.

### `SPECTRALCORE.IRFFTN`

**In plain words:** Inverse of RFFTN. `x` is rows of re, im of the half spectrum; `shape` is the size of the real result. The result is one real sample for each row.

**Call:** `=SPECTRALCORE.IRFFTN(x,shape,axes,norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `shape` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `axes` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `norm` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input: `x` has the wrong number of rows for `shape` and `axes`, or is not finite. | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** `=SPECTRALCORE.IRFFTN(x,shape,axes,norm)` with the arguments in cells. The harness in `excel-xll/tests/replay.c` replays the shared fixtures for this function and checks the result against the Rust result.

**Method:** the XLL calls `rm_spectralcore_irfftn` and copies the result to cells.

### `SPECTRALCORE.IRFFTN_U`

**In plain words:** IRFFTN with uncertainty. The result is rows of sample and standard deviation. `std_dev` is one cell for all bins or two cells for each bin.

**Call:** `=SPECTRALCORE.IRFFTN_U(x,std_dev,shape,axes,norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `std_dev` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `shape` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `axes` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `norm` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input: `std_dev` is negative or has a wrong length, or an IRFFTN error applies. | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** `=SPECTRALCORE.IRFFTN_U(x,std_dev,shape,axes,norm)` with the arguments in cells. The harness in `excel-xll/tests/replay.c` replays the shared fixtures for this function and checks the result against the Rust result.

**Method:** the XLL calls `rm_spectralcore_irfftn_u` and copies the result to cells.

### `SPECTRALCORE.HARTLEY`

**In plain words:** Hartley transform of n real samples. The result is n real values. norm: 0 backward, 1 ortho, 2 forward.

**Call:** `=SPECTRALCORE.HARTLEY(x,norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `norm` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input: `x` is empty or not finite, or `norm` is not 0 to 2. | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** `=SPECTRALCORE.HARTLEY(x,norm)` with the arguments in cells. The harness in `excel-xll/tests/replay.c` replays the shared fixtures for this function and checks the result against the Rust result.

**Method:** the XLL calls `rm_spectralcore_hartley` and copies the result to cells.

### `SPECTRALCORE.INVERSE_HARTLEY`

**In plain words:** Inverse of HARTLEY. Use the same `norm`.

**Call:** `=SPECTRALCORE.INVERSE_HARTLEY(x,norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `norm` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input: The same as HARTLEY. | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** `=SPECTRALCORE.INVERSE_HARTLEY(x,norm)` with the arguments in cells. The harness in `excel-xll/tests/replay.c` replays the shared fixtures for this function and checks the result against the Rust result.

**Method:** the XLL calls `rm_spectralcore_inverse_hartley` and copies the result to cells.

### `SPECTRALCORE.HARTLEY_U`

**In plain words:** HARTLEY with uncertainty. The result is n rows of value and standard deviation. `std_dev` is one cell for all samples or one for each sample.

**Call:** `=SPECTRALCORE.HARTLEY_U(x,std_dev,norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `std_dev` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `norm` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input: `std_dev` is negative or has a wrong length, or a HARTLEY error applies. | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** `=SPECTRALCORE.HARTLEY_U(x,std_dev,norm)` with the arguments in cells. The harness in `excel-xll/tests/replay.c` replays the shared fixtures for this function and checks the result against the Rust result.

**Method:** the XLL calls `rm_spectralcore_hartley_u` and copies the result to cells.

### `SPECTRALCORE.MDCT`

**In plain words:** Modified cosine transform of 2N real samples. The result is N values. `window` has 2N values.

**Call:** `=SPECTRALCORE.MDCT(x,window)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `window` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input: `x` has an odd length, `window` has another length than `x`, or a value is not finite. | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** `=SPECTRALCORE.MDCT(x,window)` with the arguments in cells. The harness in `excel-xll/tests/replay.c` replays the shared fixtures for this function and checks the result against the Rust result.

**Method:** the XLL calls `rm_spectralcore_mdct` and copies the result to cells.

### `SPECTRALCORE.IMDCT`

**In plain words:** Inverse of MDCT. N values give 2N windowed samples. `window` has 2N values.

**Call:** `=SPECTRALCORE.IMDCT(x,window)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `window` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input: `window` has another length than 2N, or a value is not finite. | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** `=SPECTRALCORE.IMDCT(x,window)` with the arguments in cells. The harness in `excel-xll/tests/replay.c` replays the shared fixtures for this function and checks the result against the Rust result.

**Method:** the XLL calls `rm_spectralcore_imdct` and copies the result to cells.

### `SPECTRALCORE.WALSH_HADAMARD`

**In plain words:** Walsh-Hadamard transform of n real samples; n is a power of 2. order: 0 natural, 1 sequency. norm: 0 backward, 1 ortho, 2 forward.

**Call:** `=SPECTRALCORE.WALSH_HADAMARD(x,order,norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `order` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `norm` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input: `x` is empty, not finite, or its length is not a power of 2; or `order` or `norm` is not a known code. | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** `=SPECTRALCORE.WALSH_HADAMARD(x,order,norm)` with the arguments in cells. The harness in `excel-xll/tests/replay.c` replays the shared fixtures for this function and checks the result against the Rust result.

**Method:** the XLL calls `rm_spectralcore_walsh_hadamard` and copies the result to cells.

### `SPECTRALCORE.INVERSE_WALSH_HADAMARD`

**In plain words:** Inverse of WALSH_HADAMARD. Use the same `order` and `norm`.

**Call:** `=SPECTRALCORE.INVERSE_WALSH_HADAMARD(x,order,norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `order` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |
| `norm` | range or number | see the text above | See the text above. | Finite numbers; whole numbers up to 2^53. |

**Result:** A number or a block of cells, as the text above says. The block must have room to spill.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `#NUM!` | The C function refused the input: The same as WALSH_HADAMARD. | Change the input to the limits above. |
| `#VALUE!` | An argument has the wrong type, for example text. | Give a number or a range of numbers. |

**Example:** `=SPECTRALCORE.INVERSE_WALSH_HADAMARD(x,order,norm)` with the arguments in cells. The harness in `excel-xll/tests/replay.c` replays the shared fixtures for this function and checks the result against the Rust result.

**Method:** the XLL calls `rm_spectralcore_inverse_walsh_hadamard` and copies the result to cells.

## Errors

`#NUM!`: the C library returned an error status, or a whole number is above 2^53. `#VALUE!`: an argument is not a number or a range of numbers. The XLL shows no other error.

## Number types

All numbers are 64-bit floats (double precision). A whole-number argument must be an exact integer from 0 to 2^53; above that the cell shows `#NUM!`.

## Accuracy

Each result has the same bits as the C library. The harness checks this against the fixtures for every row of the fixture results file.

## Release notes

Version 0.1: first XLL. 28 functions. Not signed, not published.

## Help

Read [c-api.md](c-api.md) for the C function behind each name. Report problems to the project owner.

## Technical notes

### Status

64-bit Excel for Windows only. Not signed. Not published.

### Build

The gate builds the XLL with these steps of `tools/gate.sh`: the static library of `capi/` for `x86_64-pc-windows-gnu`, then `x86_64-w64-mingw32-gcc -shared` of `excel-xll/src/xll.c`. The output is `target/xll/ricemath_spectralcore.xll`. The link has `-static-libgcc`.

### The declarations

The Excel C API declarations are in `excel-xll/src/xll_abi.h`. They are our own text, written from the public reference. The tree has no Microsoft SDK file and the build fetches none. We did this to avoid the SDK licence. Size checks in the source pin the layout of each structure.

### Lint and tests

The XLL builds with gcc flags `-std=c11 -O2 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Werror`. `clang-tidy` and `cppcheck` check the source. The harness `harness.exe` plays the part of Excel under wine: it loads the XLL, runs `xlAutoOpen`, calls each UDF and replays every fixture row. The wine prefix is `target/xll/wine`. The gate sets `WINEDLLOVERRIDES="mscoree,mshtml="`. A lint exception has the form `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

---

https://justanyone.com

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
