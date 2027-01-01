# Go library: ricemath-spectral-core

**Languages:** [Rust](../README.md) | [C](c-api.md) | Go | [Python](../python/README.md) | [Java](../java/README.md) | [Excel](excel.md)

This library finds the frequencies that are hidden in a list of numbers, for lists of any length, and it can also tell you how sure you can be of each result. This page tells how to use the pure Go package `spectralcore`. The page with every function in plain words is [pages/functions.md](pages/functions.md).

## Install

If the registry does not have this version, build it from the source in a clone of the repository.

- Module path: `ricemath.com/spectral-core`
- Package name: `spectralcore`
- Go version: 1.24 or newer
- Dependencies: the Go standard library only

Add these lines to the `go.mod` file of your program. Change the path in the `replace` line to the `go/` folder of your clone.

```text
require ricemath.com/spectral-core v0.1.0
replace ricemath.com/spectral-core => ../ricemath-spectral-core/go
```

## Quick start

This code turns the value 3+4i and its variance into an amplitude and a phase. Then it shows what happens with a bad input: the value 0 is zero within its uncertainty, so the function refuses it.

```go
value := spectralcore.NewComplex(3.0, 4.0)
variance := spectralcore.ComplexVariance[float64]{Re: 0.25, Im: 0.25, Covariance: 0}
polar, err := spectralcore.NewPolar(value, variance)
if err != nil {
fmt.Println("error:", err)
return
}
fmt.Printf("amplitude %.10g +- %.10g\n", polar.Amplitude, polar.AmplitudeStdDev)
fmt.Printf("phase %.10g +- %.10g\n", polar.Phase, polar.PhaseStdDev)
```

```go
zero := spectralcore.NewComplex(0.0, 0.0)
variance := spectralcore.ComplexVariance[float64]{Re: 0.25, Im: 0.25, Covariance: 0}
_, err := spectralcore.NewPolar(zero, variance)
fmt.Println("is invalid input:", errors.Is(err, spectralcore.ErrInvalidInput))
var bad *spectralcore.InvalidInputError
if errors.As(err, &bad) {
fmt.Printf("name %q, reason %q\n", bad.Name, bad.Reason)
}
fmt.Println("text:", err)
```

<!-- expected output of go/example_test.go -->

```text
amplitude 5 +- 0.5
phase 0.927295218 +- 0.1
ExampleFftScratchLen shows the scratch length of a transform of 8 samples.
is invalid input: true
name "value", reason "is zero within its uncertainty"
text: value: is zero within its uncertainty
```

The file `go/example_test.go` holds this code. A Go test (`TestDocsGoHoldsTheExample`) keeps the code and the output on this page equal to that file.

## Functions

Every function takes the type set `Float`: `float32` and `float64`. The Go function that has the suffix `U` also gives uncertainties. Each section gives one call that you can copy. The printed output is the output of the call on one test machine; the last digits can differ on yours (see Accuracy).

| Go name | Rust name | Use |
|---|---|---|
| [`NewPolar`](#newpolar) | `polar` | Turns a complex value and its variance into an amplitude and a phase, each with an uncertainty. |
| [`DftDirect`](#dftdirect) | `dft_direct` | Computes the plain Fourier sum for each bin. |
| [`DftDirectU`](#dftdirectu) | `dft_direct_u` | Like `DftDirect`, and it also gives the variance of each result. |
| [`FftScratchLen`](#fftscratchlen) | `fft_scratch_len` | Tells how long the scratch slice must be for a transform of `n` samples. |
| [`NextFastLen`](#nextfastlen) | `next_fast_len` | Finds the smallest length not below `n` that the fast method handles well, so that you can pad a list. |
| [`Fft`](#fft) | `fft` | Finds which frequencies a list of complex samples has, for a list of any length. |
| [`FftU`](#fftu) | `fft_u` | Like `Fft`, and it also gives the variance of each result. |
| [`Rfft`](#rfft) | `rfft` | Finds the frequencies of real samples. |
| [`RfftU`](#rfftu) | `rfft_u` | Like `Rfft`, and it also gives the variance of each bin. |
| [`Irfft`](#irfft) | `irfft` | Goes back from the bins of `Rfft` to real samples. |
| [`IrfftU`](#irfftu) | `irfft_u` | Like `Irfft`, and it also gives the standard uncertainty of each sample. |
| [`RealScratchLen`](#realscratchlen) | `real_scratch_len` | Tells how long the scratch slice must be for a cosine or sine transform of `n` samples. |
| [`RealTransform`](#realtransform) | `real_transform` | Computes a cosine or sine transform of types I to IV, with the numbers of `scipy. |
| [`InverseRealTransform`](#inverserealtransform) | `inverse_real_transform` | Goes back from the result of `RealTransform` of the same `kind` and `norm`. |
| [`RealTransformU`](#realtransformu) | `real_transform_u` | Like `RealTransform`, and it also gives the standard uncertainty of each result. |
| [`FftnScratchLen`](#fftnscratchlen) | `fftn_scratch_len` | Tells how long the scratch slice must be for `Fftn`. |
| [`Fftn`](#fftn) | `fftn` | Finds the frequencies in an array with several axes, as an image. |
| [`FftnU`](#fftnu) | `fftn_u` | Like `Fftn`, and it also gives the variance of each result. |
| [`Fftfreq`](#fftfreq) | `fftfreq` | Lists the frequency of each bin of `Fft`, so that you can label a spectrum. |
| [`Rfftfreq`](#rfftfreq) | `rfftfreq` | Lists the frequency of each bin of `Rfft`. |
| [`Fftshift`](#fftshift) | `fftshift` | Moves the zero frequency to the middle of each axis, in place, to draw a spectrum. |
| [`Ifftshift`](#ifftshift) | `ifftshift` | Undoes `Fftshift`, in place. |
| [`TransformAxesScratchLen`](#transformaxesscratchlen) | `transform_axes_scratch_len` | Tells how long the scratch slice must be for `TransformAxes`. |
| [`TransformAxes`](#transformaxes) | `transform_axes` | Gives each axis its own transform: Fourier, cosine or sine, or none. |
| [`TransformAxesU`](#transformaxesu) | `transform_axes_u` | Like `TransformAxes`, and it also gives the variance of each result. |
| [`FftBatchScratchLen`](#fftbatchscratchlen) | `fft_batch_scratch_len` | Tells how long the scratch slice must be for `FftBatch`. |
| [`FftBatch`](#fftbatch) | `fft_batch` | Transforms many rows of unequal length in one call. |
| [`FftBatchU`](#fftbatchu) | `fft_batch_u` | Like `FftBatch`, and it also gives the variance of each result. |
| [`RfftnScratchLen`](#rfftnscratchlen) | `rfftn_scratch_len` | Tells how long the scratch slice must be for `Rfftn` and `RfftnU`. |
| [`IrfftnScratchLen`](#irfftnscratchlen) | `irfftn_scratch_len` | Tells how long the scratch slice must be for `Irfftn` and `IrfftnU`: a copy of the half spectrum and the scratch of `Fftn`. |
| [`Rfftn`](#rfftn) | `rfftn` | Finds the frequencies of real samples in an array with several axes. |
| [`RfftnU`](#rfftnu) | `rfftn_u` | Like `Rfftn`, and it also gives the variance of each bin. |
| [`Irfftn`](#irfftn) | `irfftn` | Goes back from the half spectrum of `Rfftn` to the real array. |
| [`IrfftnU`](#irfftnu) | `irfftn_u` | Like `Irfftn`, and it also gives the standard uncertainty of each sample. |
| [`Hartley`](#hartley) | `hartley` | Computes the discrete Hartley transform of real samples. |
| [`InverseHartley`](#inversehartley) | `inverse_hartley` | Goes back from the result of `Hartley` with the same `norm`. |
| [`HartleyU`](#hartleyu) | `hartley_u` | Like `Hartley`, and it also gives the standard uncertainty of each coefficient. |
| [`Mdct`](#mdct) | `mdct` | Turns a block of `2N` samples into `N` coefficients with a window (modified discrete cosine transform). |
| [`Imdct`](#imdct) | `imdct` | Turns `N` coefficients into a block of `2N` samples. |
| [`WalshHadamard`](#walshhadamard) | `walsh_hadamard` | Computes the Walsh-Hadamard transform of real samples, in natural or sequency order. |
| [`InverseWalshHadamard`](#inversewalshhadamard) | `inverse_walsh_hadamard` | Goes back from the result of `WalshHadamard` with the same `order` and `norm`. |

All functions that write results take the output slices from you. They do not allocate. They report errors as Go `error` values (see Errors). In the examples, `c` is `spectralcore.NewComplex[float64]`. The examples need `import "fmt"` and `import spectralcore "ricemath.com/spectral-core"`.

### Plain definition and uncertainty

#### `NewPolar`

**In plain words:** Turns a complex value and its variance into an amplitude and a phase, each with an uncertainty. (Rust function `polar`.)

**Call:** `func NewPolar[T Float](value Complex[T], variance ComplexVariance[T]) (Polar[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | Complex[T] | unit of the value | The complex result. | finite |
| `variance` | ComplexVariance[T] | unit squared | Variances and covariance of the two parts. | finite, not negative |

**Result:** A `Polar[T]` with `Amplitude`, `AmplitudeStdDev`, `Phase` (radians) and `PhaseStdDev` (radians).

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*InvalidInputError` | value or variance is not finite, a variance is negative, or the value is zero within its uncertainty | Give a finite value, variances that are not negative, and a value larger than its uncertainty. |

**Example:**

```go
c := spectralcore.NewComplex[float64]
p, err := spectralcore.NewPolar(c(3, 4), spectralcore.ComplexVariance[float64]{Re: 0.25, Im: 0.25})
fmt.Println(p.Amplitude, p.Phase, err)
```

Printed output:

```text
5 0.9272952180016122 <nil>
```

**Method:** The steps of the Rust function `polar`, written in Go.

#### `DftDirect`

**In plain words:** Computes the plain Fourier sum for each bin. It is slow and exact, so use it as a reference. (Rust function `dft_direct`.)

**Call:** `func DftDirect[T Float](x []Complex[T], direction Direction, norm Norm, out []Complex[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []Complex[T] | unit of the samples | The samples. | 1 to 2^32 - 1 items, finite |
| `direction` | Direction | none | `DirectionForward` or `DirectionInverse`. | - |
| `norm` | Norm | none | `NormBackward`, `NormOrtho` or `NormForward`. | - |
| `out` | []Complex[T] | unit of x | The result. | same length as x |

**Result:** `out[k]` is the scaled sum of `x[j]` times `e^(-+2 pi i j k / N)`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*LengthError` | x is empty or too long, or out has another length | Give the right lengths. |
| `*InvalidInputError` | a value of x is not finite | Remove NaN and infinity. |

**Example:**

```go
c := spectralcore.NewComplex[float64]
x := []spectralcore.Complex[float64]{c(1, 0), c(2, 0), c(4, 0)}
out := make([]spectralcore.Complex[float64], 3)
err := spectralcore.DftDirect(x, spectralcore.DirectionForward, spectralcore.NormBackward, out)
fmt.Println(out[0], err)
```

Printed output:

```text
{7 0} <nil>
```

**Method:** The steps of the Rust function `dft_direct`, written in Go.

#### `DftDirectU`

**In plain words:** Like `DftDirect`, and it also gives the variance of each result. (Rust function `dft_direct_u`.)

**Call:** `func DftDirectU[T Float](x, stdDev []Complex[T], direction Direction, norm Norm, out []Complex[T], variance []ComplexVariance[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []Complex[T] | unit of the samples | The samples. | finite |
| `stdDev` | []Complex[T] | unit of x | Standard uncertainty of the real and imaginary part of each sample. | same length as x, not negative |
| `direction, norm` | Direction, Norm | none | As in `DftDirect`. | - |
| `out, variance` | []Complex[T], []ComplexVariance[T] | unit of x, and its square | The result and its variances. | same length as x |

**Result:** `out` as in `DftDirect`; `variance[k]` is the variance and covariance of bin `k`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*LengthError` | a slice has the wrong length | Give the right lengths. |
| `*InvalidInputError` | a value is not finite or a standard uncertainty is negative | Fix the data. |

**Example:**

```go
c := spectralcore.NewComplex[float64]
x := []spectralcore.Complex[float64]{c(1, 0), c(2, 0)}
sd := []spectralcore.Complex[float64]{c(0.1, 0.1), c(0.1, 0.1)}
out := make([]spectralcore.Complex[float64], 2)
v := make([]spectralcore.ComplexVariance[float64], 2)
err := spectralcore.DftDirectU(x, sd, spectralcore.DirectionForward, spectralcore.NormBackward, out, v)
fmt.Println(out[0], v[0], err)
```

Printed output:

```text
{3 0} {0.020000000000000004 0.020000000000000004 0} <nil>
```

**Method:** The steps of the Rust function `dft_direct_u`, written in Go.

### Fourier transforms of any length

#### `FftScratchLen`

**In plain words:** Tells how long the scratch slice must be for a transform of `n` samples. (Rust function `fft_scratch_len`.)

**Call:** `func FftScratchLen(n int) int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | samples | The length of the transform. | 1 or more |

**Result:** The number of complex items for `scratch`. It saturates at the largest `int`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| none | The function has no error. | - |

**Example:**

```go
fmt.Println(spectralcore.FftScratchLen(8))
```

Printed output:

```text
16
```

**Method:** The steps of the Rust function `fft_scratch_len`, written in Go.

#### `NextFastLen`

**In plain words:** Finds the smallest length not below `n` that the fast method handles well, so that you can pad a list. (Rust function `next_fast_len`.)

**Call:** `func NextFastLen(n int) (int, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | samples | The length that you have. | 0 to 2^32 - 1 |

**Result:** The smallest length of at least `n` with only the factors 2, 3 and 5.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*OverflowError` | the result does not fit | Use a smaller n. |

**Example:**

```go
n, err := spectralcore.NextFastLen(13)
fmt.Println(n, err)
```

Printed output:

```text
15 <nil>
```

**Method:** The steps of the Rust function `next_fast_len`, written in Go.

#### `Fft`

**In plain words:** Finds which frequencies a list of complex samples has, for a list of any length. It is the main transform. (Rust function `fft`.)

**Call:** `func Fft[T Float](x []Complex[T], direction Direction, norm Norm, out, scratch []Complex[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []Complex[T] | unit of the samples | The samples. | 1 to 2^32 - 1 items, finite |
| `direction` | Direction | none | `DirectionForward` or `DirectionInverse`. | - |
| `norm` | Norm | none | `NormBackward`, `NormOrtho` or `NormForward`. | - |
| `out` | []Complex[T] | unit of x | The result. | same length as x |
| `scratch` | []Complex[T] | complex items | Work space. | at least `FftScratchLen(len(x))` items |

**Result:** `out[k]` is the scaled sum of `x[j]` times `e^(-+2 pi i j k / N)`, as in NumPy `fft`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*LengthError` | x is empty or too long, out has another length, or scratch is too short | Give the right lengths. |
| `*InvalidInputError` | a value of x is not finite | Remove NaN and infinity. out is unchanged. |

**Example:**

```go
c := spectralcore.NewComplex[float64]
x := []spectralcore.Complex[float64]{c(1, 0), c(2, 0), c(4, 0)}
out := make([]spectralcore.Complex[float64], 3)
scratch := make([]spectralcore.Complex[float64], spectralcore.FftScratchLen(3))
err := spectralcore.Fft(x, spectralcore.DirectionForward, spectralcore.NormBackward, out, scratch)
fmt.Println(out[0], err)
```

Printed output:

```text
{7 0} <nil>
```

**Method:** The steps of the Rust function `fft`, written in Go.

#### `FftU`

**In plain words:** Like `Fft`, and it also gives the variance of each result. (Rust function `fft_u`.)

**Call:** `func FftU[T Float](x, stdDev []Complex[T], direction Direction, norm Norm, out []Complex[T], variance []ComplexVariance[T], scratch []Complex[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []Complex[T] | unit of the samples | The samples. | 1 to 2^32 - 1 items, finite |
| `stdDev` | []Complex[T] | unit of x | Standard uncertainty of each sample. | same length as x, not negative |
| `direction` | Direction | none | `DirectionForward` or `DirectionInverse`. | - |
| `norm` | Norm | none | `NormBackward`, `NormOrtho` or `NormForward`. | - |
| `out, variance` | []Complex[T], []ComplexVariance[T] | unit of x, and its square | The result and its variances. | same length as the result |
| `scratch` | []Complex[T] | complex items | Work space. | at least `FftScratchLen(len(x))` items |

**Result:** `out` as in `Fft`; `variance[k]` for each bin.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*LengthError` | x is empty or too long, out has another length, or scratch is too short | Give the right lengths. |
| `*InvalidInputError` | a value of x is not finite | Remove NaN and infinity. out is unchanged. |

**Example:**

```go
c := spectralcore.NewComplex[float64]
x := []spectralcore.Complex[float64]{c(1, 0), c(2, 0), c(4, 0)}
sd := []spectralcore.Complex[float64]{c(0.1, 0), c(0.1, 0), c(0.1, 0)}
out := make([]spectralcore.Complex[float64], 3)
v := make([]spectralcore.ComplexVariance[float64], 3)
scratch := make([]spectralcore.Complex[float64], spectralcore.FftScratchLen(3))
err := spectralcore.FftU(x, sd, spectralcore.DirectionForward, spectralcore.NormBackward, out, v, scratch)
fmt.Println(out[0], v[0], err)
```

Printed output:

```text
{7 0} {0.030000000000000006 0 0} <nil>
```

**Method:** The steps of the Rust function `fft_u`, written in Go.

#### `Rfft`

**In plain words:** Finds the frequencies of real samples. It gives only the bins from frequency 0 up, because the others mirror them. (Rust function `rfft`.)

**Call:** `func Rfft[T Float](x []T, norm Norm, out, scratch []Complex[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []T | unit of the samples | Real samples. | 1 to 2^32 - 1 items, finite |
| `norm` | Norm | none | As in `Fft`. | - |
| `out` | []Complex[T] | unit of x | Bins 0 to N / 2. | `len(x)/2 + 1` items |
| `scratch` | []Complex[T] | complex items | Work space. | at least `FftScratchLen(len(x))` items |

**Result:** `out[k]` for `k` = 0 to N / 2, as NumPy `rfft`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*LengthError` | x is empty or too long, or out or scratch has the wrong length | Give the right lengths. |
| `*InvalidInputError` | a value of x is not finite | Remove NaN and infinity. |

**Example:**

```go
x := []float64{1, 2, 4, 8}
out := make([]spectralcore.Complex[float64], 3)
scratch := make([]spectralcore.Complex[float64], spectralcore.FftScratchLen(4))
err := spectralcore.Rfft(x, spectralcore.NormBackward, out, scratch)
fmt.Println(out, err)
```

Printed output:

```text
[{15 0} {-3 6} {-5 0}] <nil>
```

**Method:** The steps of the Rust function `rfft`, written in Go.

#### `RfftU`

**In plain words:** Like `Rfft`, and it also gives the variance of each bin. (Rust function `rfft_u`.)

**Call:** `func RfftU[T Float](x, stdDev []T, norm Norm, out []Complex[T], variance []ComplexVariance[T], scratch []Complex[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []T | unit of the samples | Real samples. | 1 to 2^32 - 1 items, finite |
| `stdDev` | []T | unit of x | Standard uncertainty of each sample. | same length as x, not negative |
| `norm` | Norm | none | As in `Fft`. | - |
| `out, variance` | []Complex[T], []ComplexVariance[T] | unit of x, and its square | The result and its variances. | same length as the result |
| `scratch` | []Complex[T] | complex items | Work space. | at least `FftScratchLen(len(x))` items |

**Result:** `out` as in `Rfft`; `variance[k]` for each bin.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*LengthError` | x is empty or too long, or out or scratch has the wrong length | Give the right lengths. |
| `*InvalidInputError` | a value of x is not finite | Remove NaN and infinity. |

**Example:**

```go
x := []float64{1, 2, 4, 8}
sd := []float64{0.1, 0.1, 0.1, 0.1}
out := make([]spectralcore.Complex[float64], 3)
v := make([]spectralcore.ComplexVariance[float64], 3)
scratch := make([]spectralcore.Complex[float64], spectralcore.FftScratchLen(4))
err := spectralcore.RfftU(x, sd, spectralcore.NormBackward, out, v, scratch)
fmt.Println(out[1], v[1], err)
```

Printed output:

```text
{-3 6} {0.020000000000000004 0.020000000000000004 0} <nil>
```

**Method:** The steps of the Rust function `rfft_u`, written in Go.

#### `Irfft`

**In plain words:** Goes back from the bins of `Rfft` to real samples. Give the length N in `out`. (Rust function `irfft`.)

**Call:** `func Irfft[T Float](x []Complex[T], norm Norm, out []T, scratch []Complex[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []Complex[T] | unit of the bins | Bins 0 to N / 2. | `len(out)/2 + 1` items, finite |
| `norm` | Norm | none | As in `Fft`. | - |
| `out` | []T | unit of x | Real samples. | 1 to 2^32 - 1 items |
| `scratch` | []Complex[T] | complex items | Work space. | at least `FftScratchLen(len(out))` items |

**Result:** `out[j]`, the real samples, as NumPy `irfft`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*LengthError` | x is empty or too long, or out or scratch has the wrong length | Give the right lengths. |
| `*InvalidInputError` | a value of x is not finite | Remove NaN and infinity. |

**Example:**

```go
c := spectralcore.NewComplex[float64]
x := []spectralcore.Complex[float64]{c(15, 0), c(-3, 6), c(-5, 0)}
out := make([]float64, 4)
scratch := make([]spectralcore.Complex[float64], spectralcore.FftScratchLen(4))
err := spectralcore.Irfft(x, spectralcore.NormBackward, out, scratch)
fmt.Println(out, err)
```

Printed output:

```text
[1 2 4 8] <nil>
```

**Method:** The steps of the Rust function `irfft`, written in Go.

#### `IrfftU`

**In plain words:** Like `Irfft`, and it also gives the standard uncertainty of each sample. (Rust function `irfft_u`.)

**Call:** `func IrfftU[T Float](x, stdDev []Complex[T], norm Norm, out, outStdDev []T, scratch []Complex[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []Complex[T] | unit of the bins | Bins 0 to N / 2. | `len(out)/2 + 1` items, finite |
| `stdDev` | []Complex[T] | unit of x | Standard uncertainty of each bin. | same length as x, not negative |
| `norm` | Norm | none | As in `Fft`. | - |
| `out, outStdDev` | []T | unit of x | Samples and their standard uncertainty. | same length |
| `scratch` | []Complex[T] | complex items | Work space. | at least `FftScratchLen(len(out))` items |

**Result:** `out` as in `Irfft`; `outStdDev[j]` for each sample.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*LengthError` | x is empty or too long, or out or scratch has the wrong length | Give the right lengths. |
| `*InvalidInputError` | a value of x is not finite | Remove NaN and infinity. |

**Example:**

```go
c := spectralcore.NewComplex[float64]
x := []spectralcore.Complex[float64]{c(15, 0), c(-3, 6), c(-5, 0)}
sd := []spectralcore.Complex[float64]{c(0.1, 0.1), c(0.1, 0.1), c(0.1, 0.1)}
out := make([]float64, 4)
sdo := make([]float64, 4)
scratch := make([]spectralcore.Complex[float64], spectralcore.FftScratchLen(4))
err := spectralcore.IrfftU(x, sd, spectralcore.NormBackward, out, sdo, scratch)
fmt.Println(out[0], sdo[0], err)
```

Printed output:

```text
1 0.06123724356957946 <nil>
```

**Method:** The steps of the Rust function `irfft_u`, written in Go.

### Cosine and sine transforms

#### `RealScratchLen`

**In plain words:** Tells how long the scratch slice must be for a cosine or sine transform of `n` samples. (Rust function `real_scratch_len`.)

**Call:** `func RealScratchLen(n int, kind RealKind) int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | samples | Number of samples. | as the transform needs |
| `kind` | RealKind | none | `RealKindDct1` to `RealKindDct4`, `RealKindDst1` to `RealKindDst4`. | - |

**Result:** The number of complex items for `scratch`. It saturates at the largest `int`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| none | The function has no error. | - |

**Example:**

```go
fmt.Println(spectralcore.RealScratchLen(8, spectralcore.RealKindDct2))
```

Printed output:

```text
64
```

**Method:** The steps of the Rust function `real_scratch_len`, written in Go.

#### `RealTransform`

**In plain words:** Computes a cosine or sine transform of types I to IV, with the numbers of `scipy.fft`. (Rust function `real_transform`.)

**Call:** `func RealTransform[T Float](x []T, kind RealKind, norm Norm, out []T, scratch []Complex[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []T | unit of the samples | Real samples. | finite; at least 2 for DCT-I |
| `kind` | RealKind | none | The transform type. | - |
| `norm` | Norm | none | As in `Fft`. | - |
| `out` | []T | unit of x | The result. | same length as x |
| `scratch` | []Complex[T] | complex items | Work space. | at least `RealScratchLen(len(x), kind)` items |

**Result:** `out`, real numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*LengthError` | a slice has the wrong length, or DCT-I has fewer than two samples | Give the right lengths. |
| `*InvalidInputError` | a value of x is not finite | Remove NaN and infinity. |

**Example:**

```go
x := []float64{1, 2, 4, 8}
out := make([]float64, 4)
scratch := make([]spectralcore.Complex[float64], spectralcore.RealScratchLen(4, spectralcore.RealKindDct2))
err := spectralcore.RealTransform(x, spectralcore.RealKindDct2, spectralcore.NormBackward, out, scratch)
fmt.Println(out, err)
```

Printed output:

```text
[30 -14.465047184618374 4.242640687119284 -1.6620499230661077] <nil>
```

**Method:** The steps of the Rust function `real_transform`, written in Go.

#### `InverseRealTransform`

**In plain words:** Goes back from the result of `RealTransform` of the same `kind` and `norm`. (Rust function `inverse_real_transform`.)

**Call:** `func InverseRealTransform[T Float](x []T, kind RealKind, norm Norm, out []T, scratch []Complex[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []T | unit of the samples | Real samples. | finite; at least 2 for DCT-I |
| `kind` | RealKind | none | The transform type. | - |
| `norm` | Norm | none | As in `Fft`. | - |
| `out` | []T | unit of x | The result. | same length as x |
| `scratch` | []Complex[T] | complex items | Work space. | at least `RealScratchLen(len(x), kind)` items |

**Result:** `out`, real numbers; the inverse of `RealTransform`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*LengthError` | a slice has the wrong length, or DCT-I has fewer than two samples | Give the right lengths. |
| `*InvalidInputError` | a value of x is not finite | Remove NaN and infinity. |

**Example:**

```go
x := []float64{1, 2, 4, 8}
out := make([]float64, 4)
scratch := make([]spectralcore.Complex[float64], spectralcore.RealScratchLen(4, spectralcore.RealKindDct2))
err := spectralcore.InverseRealTransform(x, spectralcore.RealKindDct2, spectralcore.NormBackward, out, scratch)
fmt.Println(out, err)
```

Printed output:

```text
[2.0594134121723706 -2.238524130026576 1.0743105676534812 -0.39519984979927525] <nil>
```

**Method:** The steps of the Rust function `inverse_real_transform`, written in Go.

#### `RealTransformU`

**In plain words:** Like `RealTransform`, and it also gives the standard uncertainty of each result. (Rust function `real_transform_u`.)

**Call:** `func RealTransformU[T Float](x, stdDev []T, kind RealKind, norm Norm, out, stdOut []T, scratch []Complex[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []T | unit of the samples | Real samples. | finite; at least 2 for DCT-I |
| `stdDev` | []T | unit of x | Standard uncertainty of each sample. | same length as x, not negative |
| `kind` | RealKind | none | The transform type. | - |
| `norm` | Norm | none | As in `Fft`. | - |
| `out, stdOut` | []T | unit of x | Result and its standard uncertainty. | same length as x |
| `scratch` | []Complex[T] | complex items | Work space. | at least `RealScratchLen(len(x), kind)` items |

**Result:** `out` as in `RealTransform`; `stdOut`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*LengthError` | a slice has the wrong length, or DCT-I has fewer than two samples | Give the right lengths. |
| `*InvalidInputError` | a value of x is not finite | Remove NaN and infinity. |

**Example:**

```go
x := []float64{1, 2, 4, 8}
out := make([]float64, 4)
scratch := make([]spectralcore.Complex[float64], spectralcore.RealScratchLen(4, spectralcore.RealKindDct2))
sd := []float64{0.1, 0.1, 0.1, 0.1}
so := make([]float64, 4)
err := spectralcore.RealTransformU(x, sd, spectralcore.RealKindDct2, spectralcore.NormBackward, out, so, scratch)
fmt.Println(out[0], so[0], err)
```

Printed output:

```text
30 0.4 <nil>
```

**Method:** The steps of the Rust function `real_transform_u`, written in Go.

### Arrays, frequencies and shifts

#### `FftnScratchLen`

**In plain words:** Tells how long the scratch slice must be for `Fftn`. (Rust function `fftn_scratch_len`.)

**Call:** `func FftnScratchLen(shape []int, axes []int) int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | []int | items | Length of each axis, first axis varies slowest. | each 1 to 2^32 - 1 |
| `axes` | []int | none | Axes to transform. | in the shape, no repeat |

**Result:** The number of complex items for `scratch`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| none | The function has no error. | - |

**Example:**

```go
fmt.Println(spectralcore.FftnScratchLen([]int{2, 3}, []int{0, 1}))
```

Printed output:

```text
12
```

**Method:** The steps of the Rust function `fftn_scratch_len`, written in Go.

#### `Fftn`

**In plain words:** Finds the frequencies in an array with several axes, as an image. (Rust function `fftn`.)

**Call:** `func Fftn[T Float](x []Complex[T], shape, axes []int, direction Direction, norm Norm, out, scratch []Complex[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []Complex[T] | unit of the samples | Array data in row-major order. | as many items as the shape, finite |
| `shape` | []int | items | Length of each axis, first axis varies slowest. | each 1 to 2^32 - 1 |
| `axes` | []int | none | Axes to transform. | in the shape, no repeat |
| `direction, norm` | Direction, Norm | none | As in `Fft`. | - |
| `out` | []Complex[T] | unit of x | The result. | same length as x |
| `scratch` | []Complex[T] | complex items | Work space. | at least `FftnScratchLen` items |

**Result:** `out` with the shape of `x`, as NumPy `fftn`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*InvalidInputError` | a shape length is 0 or too large, an axis repeats or is not in the shape, or a value is not finite | Fix shape, axes or data. |
| `*LengthError` | x, out or scratch has the wrong length | Give the right lengths. |
| `*OverflowError` | the shape has too many items | Use a smaller shape. |

**Example:**

```go
c := spectralcore.NewComplex[float64]
x := []spectralcore.Complex[float64]{c(1, 0), c(2, 0), c(3, 0), c(4, 0), c(5, 0), c(6, 0)}
shape, axes := []int{2, 3}, []int{0, 1}
out := make([]spectralcore.Complex[float64], 6)
scratch := make([]spectralcore.Complex[float64], spectralcore.FftnScratchLen(shape, axes))
err := spectralcore.Fftn(x, shape, axes, spectralcore.DirectionForward, spectralcore.NormBackward, out, scratch)
fmt.Println(out[0], err)
```

Printed output:

```text
{21 0} <nil>
```

**Method:** The steps of the Rust function `fftn`, written in Go.

#### `FftnU`

**In plain words:** Like `Fftn`, and it also gives the variance of each result. (Rust function `fftn_u`.)

**Call:** `func FftnU[T Float](x, stdDev []Complex[T], shape, axes []int, direction Direction, norm Norm, out []Complex[T], variance []ComplexVariance[T], scratch []Complex[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []Complex[T] | unit of the samples | Array data in row-major order. | as many items as the shape, finite |
| `stdDev` | []Complex[T] | unit of x | Standard uncertainty of each item. | same length as x, not negative |
| `shape` | []int | items | Length of each axis, first axis varies slowest. | each 1 to 2^32 - 1 |
| `axes` | []int | none | Axes to transform. | in the shape, no repeat |
| `direction, norm` | Direction, Norm | none | As in `Fft`. | - |
| `out` | []Complex[T] | unit of x | The result. | same length as x |
| `out, variance` | []Complex[T], []ComplexVariance[T] | unit of x, and its square | The result and its variances. | same length as the result |
| `scratch` | []Complex[T] | complex items | Work space. | at least `FftnScratchLen` items |

**Result:** `out` as in `Fftn`; `variance`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*InvalidInputError` | a shape length is 0 or too large, an axis repeats or is not in the shape, or a value is not finite | Fix shape, axes or data. |
| `*LengthError` | x, out or scratch has the wrong length | Give the right lengths. |
| `*OverflowError` | the shape has too many items | Use a smaller shape. |

**Example:**

```go
c := spectralcore.NewComplex[float64]
x := []spectralcore.Complex[float64]{c(1, 0), c(2, 0), c(3, 0), c(4, 0), c(5, 0), c(6, 0)}
shape, axes := []int{2, 3}, []int{0, 1}
out := make([]spectralcore.Complex[float64], 6)
scratch := make([]spectralcore.Complex[float64], spectralcore.FftnScratchLen(shape, axes))
sd := make([]spectralcore.Complex[float64], 6)
for i := range sd {
	sd[i] = c(0.1, 0)
}
v := make([]spectralcore.ComplexVariance[float64], 6)
err := spectralcore.FftnU(x, sd, shape, axes, spectralcore.DirectionForward, spectralcore.NormBackward, out, v, scratch)
fmt.Println(out[0], v[0], err)
```

Printed output:

```text
{21 0} {0.06000000000000001 0 0} <nil>
```

**Method:** The steps of the Rust function `fftn_u`, written in Go.

#### `Fftfreq`

**In plain words:** Lists the frequency of each bin of `Fft`, so that you can label a spectrum. (Rust function `fftfreq`.)

**Call:** `func Fftfreq[T Float](spacing T, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spacing` | T | unit of time | Time between samples. | not 0, finite |
| `out` | []T | 1 / unit of spacing | The frequencies. | 1 to 2^32 - 1 items |

**Result:** `out` in the order of NumPy `fftfreq`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*LengthError` | out is empty or too long | Give a slice. |
| `*InvalidInputError` | spacing is 0 or not finite | Give a good spacing. |

**Example:**

```go
out := make([]float64, 4)
err := spectralcore.Fftfreq(0.5, out)
fmt.Println(out, err)
```

Printed output:

```text
[0 0.5 -1 -0.5] <nil>
```

**Method:** The steps of the Rust function `fftfreq`, written in Go.

#### `Rfftfreq`

**In plain words:** Lists the frequency of each bin of `Rfft`. (Rust function `rfftfreq`.)

**Call:** `func Rfftfreq[T Float](n int, spacing T, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | int | samples | Length of the transform. | 1 to 2^32 - 1 |
| `spacing` | T | unit of time | Time between samples. | not 0, finite |
| `out` | []T | 1 / unit of spacing | The frequencies. | `n/2 + 1` items |

**Result:** `out[k] = k / (n * spacing)`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*LengthError` | n is 0 or too large, or out has the wrong length | Fix n or out. |
| `*InvalidInputError` | spacing is 0 or not finite | Give a good spacing. |

**Example:**

```go
out := make([]float64, 3)
err := spectralcore.Rfftfreq(4, 0.5, out)
fmt.Println(out, err)
```

Printed output:

```text
[0 0.5 1] <nil>
```

**Method:** The steps of the Rust function `rfftfreq`, written in Go.

#### `Fftshift`

**In plain words:** Moves the zero frequency to the middle of each axis, in place, to draw a spectrum. (Rust function `fftshift`.)

**Call:** `func Fftshift[S any](x []S, shape, axes []int) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []S | any | The items, in row-major order. | as many items as the shape |
| `shape, axes` | []int | items | As in `Fftn`. | - |

**Result:** `x` is changed in place.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*InvalidInputError` | an axis repeats or is not in the shape | Fix the axes. |
| `*LengthError` | x does not have the items of the shape | Fix x or shape. |

**Example:**

```go
x := []int{0, 1, 2, 3, -4, -3, -2, -1}
err := spectralcore.Fftshift(x, []int{8}, []int{0})
fmt.Println(x, err)
```

Printed output:

```text
[-4 -3 -2 -1 0 1 2 3] <nil>
```

**Method:** The steps of the Rust function `fftshift`, written in Go.

#### `Ifftshift`

**In plain words:** Undoes `Fftshift`, in place. (Rust function `ifftshift`.)

**Call:** `func Ifftshift[S any](x []S, shape, axes []int) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []S | any | The items, in row-major order. | as many items as the shape |
| `shape, axes` | []int | items | As in `Fftn`. | - |

**Result:** `x` is changed in place.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*InvalidInputError` | an axis repeats or is not in the shape | Fix the axes. |
| `*LengthError` | x does not have the items of the shape | Fix x or shape. |

**Example:**

```go
x := []int{-4, -3, -2, -1, 0, 1, 2, 3}
err := spectralcore.Ifftshift(x, []int{8}, []int{0})
fmt.Println(x, err)
```

Printed output:

```text
[0 1 2 3 -4 -3 -2 -1] <nil>
```

**Method:** The steps of the Rust function `ifftshift`, written in Go.

### Mixed axes and batches

#### `TransformAxesScratchLen`

**In plain words:** Tells how long the scratch slice must be for `TransformAxes`. (Rust function `transform_axes_scratch_len`.)

**Call:** `func TransformAxesScratchLen(shape []int, kinds []AxisKind) int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | []int | items | Length of each axis. | each 1 to 2^32 - 1 |
| `kinds` | []AxisKind | none | One for each axis: `NoAxis()`, `FourierAxis(direction)` or `RealAxis(kind)`. | same length as shape |

**Result:** The number of complex items for `scratch`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| none | The function has no error. | - |

**Example:**

```go
kinds := []spectralcore.AxisKind{spectralcore.FourierAxis(spectralcore.DirectionForward), spectralcore.RealAxis(spectralcore.RealKindDct2)}
fmt.Println(spectralcore.TransformAxesScratchLen([]int{2, 3}, kinds))
```

Printed output:

```text
36
```

**Method:** The steps of the Rust function `transform_axes_scratch_len`, written in Go.

#### `TransformAxes`

**In plain words:** Gives each axis its own transform: Fourier, cosine or sine, or none. (Rust function `transform_axes`.)

**Call:** `func TransformAxes[T Float](x []Complex[T], shape []int, kinds []AxisKind, norm Norm, out, scratch []Complex[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []Complex[T] | unit of the samples | Array data, row-major. | as many items as the shape, finite |
| `shape` | []int | items | Length of each axis. | each 1 to 2^32 - 1 |
| `kinds` | []AxisKind | none | One for each axis: `NoAxis()`, `FourierAxis(direction)` or `RealAxis(kind)`. | same length as shape |
| `norm` | Norm | none | As in `Fft`. | - |
| `out` | []Complex[T] | unit of x | The result. | same length as x |
| `scratch` | []Complex[T] | complex items | Work space. | at least `TransformAxesScratchLen` items |

**Result:** `out` with the shape of `x`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*InvalidInputError` | a shape length is 0 or too large, or a value is not finite | Fix shape or data. |
| `*LengthError` | kinds, x, out or scratch has the wrong length | Give the right lengths. |
| `*OverflowError` | the shape has too many items | Use a smaller shape. |

**Example:**

```go
c := spectralcore.NewComplex[float64]
x := []spectralcore.Complex[float64]{c(1, 0), c(2, 0), c(3, 0), c(4, 0), c(5, 0), c(6, 0)}
shape := []int{2, 3}
kinds := []spectralcore.AxisKind{spectralcore.FourierAxis(spectralcore.DirectionForward), spectralcore.RealAxis(spectralcore.RealKindDct2)}
out := make([]spectralcore.Complex[float64], 6)
scratch := make([]spectralcore.Complex[float64], spectralcore.TransformAxesScratchLen(shape, kinds))
err := spectralcore.TransformAxes(x, shape, kinds, spectralcore.NormBackward, out, scratch)
fmt.Println(out[0], err)
```

Printed output:

```text
{42 0} <nil>
```

**Method:** The steps of the Rust function `transform_axes`, written in Go.

#### `TransformAxesU`

**In plain words:** Like `TransformAxes`, and it also gives the variance of each result. (Rust function `transform_axes_u`.)

**Call:** `func TransformAxesU[T Float](x, stdDev []Complex[T], shape []int, kinds []AxisKind, norm Norm, out []Complex[T], variance []ComplexVariance[T], scratch []Complex[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []Complex[T] | unit of the samples | Array data, row-major. | as many items as the shape, finite |
| `stdDev` | []Complex[T] | unit of x | Standard uncertainty of each item. | same length as x, not negative |
| `shape` | []int | items | Length of each axis. | each 1 to 2^32 - 1 |
| `kinds` | []AxisKind | none | One for each axis: `NoAxis()`, `FourierAxis(direction)` or `RealAxis(kind)`. | same length as shape |
| `norm` | Norm | none | As in `Fft`. | - |
| `out, variance` | []Complex[T], []ComplexVariance[T] | unit of x, and its square | The result and its variances. | same length as the result |
| `scratch` | []Complex[T] | complex items | Work space. | at least `TransformAxesScratchLen` items |

**Result:** `out` as in `TransformAxes`; `variance`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*InvalidInputError` | a shape length is 0 or too large, or a value is not finite | Fix shape or data. |
| `*LengthError` | kinds, x, out or scratch has the wrong length | Give the right lengths. |
| `*OverflowError` | the shape has too many items | Use a smaller shape. |

**Example:**

```go
c := spectralcore.NewComplex[float64]
x := []spectralcore.Complex[float64]{c(1, 0), c(2, 0), c(3, 0), c(4, 0), c(5, 0), c(6, 0)}
shape := []int{2, 3}
kinds := []spectralcore.AxisKind{spectralcore.FourierAxis(spectralcore.DirectionForward), spectralcore.RealAxis(spectralcore.RealKindDct2)}
out := make([]spectralcore.Complex[float64], 6)
scratch := make([]spectralcore.Complex[float64], spectralcore.TransformAxesScratchLen(shape, kinds))
sd := make([]spectralcore.Complex[float64], 6)
for i := range sd {
	sd[i] = c(0.1, 0)
}
v := make([]spectralcore.ComplexVariance[float64], 6)
err := spectralcore.TransformAxesU(x, sd, shape, kinds, spectralcore.NormBackward, out, v, scratch)
fmt.Println(out[0], v[0], err)
```

Printed output:

```text
{42 0} {0.24000000000000005 0 0} <nil>
```

**Method:** The steps of the Rust function `transform_axes_u`, written in Go.

#### `FftBatchScratchLen`

**In plain words:** Tells how long the scratch slice must be for `FftBatch`. (Rust function `fft_batch_scratch_len`.)

**Call:** `func FftBatchScratchLen(offsets []int) int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `offsets` | []int | items | Row limits. | start at 0, do not fall |

**Result:** The scratch of the longest row, in complex items.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| none | The function has no error. | - |

**Example:**

```go
fmt.Println(spectralcore.FftBatchScratchLen([]int{0, 2, 5}))
```

Printed output:

```text
6
```

**Method:** The steps of the Rust function `fft_batch_scratch_len`, written in Go.

#### `FftBatch`

**In plain words:** Transforms many rows of unequal length in one call. (Rust function `fft_batch`.)

**Call:** `func FftBatch[T Float](x []Complex[T], offsets []int, direction Direction, norm Norm, out, scratch []Complex[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []Complex[T] | unit of the samples | All rows, one after the other. | finite |
| `offsets` | []int | items | Row `i` is `x[offsets[i]:offsets[i+1]]`. | start at 0, do not fall, end at `len(x)` |
| `direction, norm` | Direction, Norm | none | As in `Fft`. | - |
| `out` | []Complex[T] | unit of x | The result. | same length as x |
| `scratch` | []Complex[T] | complex items | Work space. | at least `FftBatchScratchLen(offsets)` items |

**Result:** `out` holds the transform of each row, in the place of the row.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*InvalidInputError` | the offsets break the rules, a row is too long, or a value is not finite | Fix offsets or data. |
| `*LengthError` | out or scratch has the wrong length | Give the right lengths. |

**Example:**

```go
c := spectralcore.NewComplex[float64]
x := []spectralcore.Complex[float64]{c(1, 0), c(2, 0), c(1, 0), c(2, 0), c(4, 0)}
offsets := []int{0, 2, 5}
out := make([]spectralcore.Complex[float64], 5)
scratch := make([]spectralcore.Complex[float64], spectralcore.FftBatchScratchLen(offsets))
err := spectralcore.FftBatch(x, offsets, spectralcore.DirectionForward, spectralcore.NormBackward, out, scratch)
fmt.Println(out, err)
```

Printed output:

```text
[{3 0} {-1 0} {7 0} {-1.9999999999999987 1.7320508075688776} {-1.9999999999999987 -1.7320508075688776}] <nil>
```

**Method:** The steps of the Rust function `fft_batch`, written in Go.

#### `FftBatchU`

**In plain words:** Like `FftBatch`, and it also gives the variance of each result. (Rust function `fft_batch_u`.)

**Call:** `func FftBatchU[T Float](x, stdDev []Complex[T], offsets []int, direction Direction, norm Norm, out []Complex[T], variance []ComplexVariance[T], scratch []Complex[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []Complex[T] | unit of the samples | All rows, one after the other. | finite |
| `stdDev` | []Complex[T] | unit of x | Standard uncertainty of each item. | same length as x, not negative |
| `offsets` | []int | items | Row `i` is `x[offsets[i]:offsets[i+1]]`. | start at 0, do not fall, end at `len(x)` |
| `direction, norm` | Direction, Norm | none | As in `Fft`. | - |
| `out, variance` | []Complex[T], []ComplexVariance[T] | unit of x, and its square | The result and its variances. | same length as the result |
| `scratch` | []Complex[T] | complex items | Work space. | at least `FftBatchScratchLen(offsets)` items |

**Result:** `out` as in `FftBatch`; `variance`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*InvalidInputError` | the offsets break the rules, a row is too long, or a value is not finite | Fix offsets or data. |
| `*LengthError` | out or scratch has the wrong length | Give the right lengths. |

**Example:**

```go
c := spectralcore.NewComplex[float64]
x := []spectralcore.Complex[float64]{c(1, 0), c(2, 0), c(1, 0), c(2, 0), c(4, 0)}
offsets := []int{0, 2, 5}
out := make([]spectralcore.Complex[float64], 5)
scratch := make([]spectralcore.Complex[float64], spectralcore.FftBatchScratchLen(offsets))
sd := make([]spectralcore.Complex[float64], 5)
for i := range sd {
	sd[i] = c(0.1, 0)
}
v := make([]spectralcore.ComplexVariance[float64], 5)
err := spectralcore.FftBatchU(x, sd, offsets, spectralcore.DirectionForward, spectralcore.NormBackward, out, v, scratch)
fmt.Println(out[0], v[0], err)
```

Printed output:

```text
{3 0} {0.020000000000000004 0 0} <nil>
```

**Method:** The steps of the Rust function `fft_batch_u`, written in Go.

### Real arrays and more transforms

#### `RfftnScratchLen`

**In plain words:** Tells how long the scratch slice must be for `Rfftn` and `RfftnU`. (Rust function `rfftn_scratch_len`.)

**Call:** `func RfftnScratchLen(shape, axes []int) int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | []int | items | Length of each axis, first axis varies slowest. | each 1 to 2^32 - 1 |
| `axes` | []int | none | Axes to transform; the last one has the half spectrum. | at least one, in the shape, no repeat |

**Result:** The number of complex items for `scratch`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| none | The function has no error. | - |

**Example:**

```go
fmt.Println(spectralcore.RfftnScratchLen([]int{2, 4}, []int{0, 1}))
```

Printed output:

```text
16
```

**Method:** The steps of the Rust function `rfftn_scratch_len`, written in Go.

#### `IrfftnScratchLen`

**In plain words:** Tells how long the scratch slice must be for `Irfftn` and `IrfftnU`: a copy of the half spectrum and the scratch of `Fftn`. (Rust function `irfftn_scratch_len`.)

**Call:** `func IrfftnScratchLen(shape, axes []int) int`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `shape` | []int | items | Length of each axis, first axis varies slowest. | each 1 to 2^32 - 1 |
| `axes` | []int | none | Axes to transform; the last one has the half spectrum. | at least one, in the shape, no repeat |

**Result:** The number of complex items for `scratch`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| none | The function has no error. | - |

**Example:**

```go
fmt.Println(spectralcore.IrfftnScratchLen([]int{2, 4}, []int{0, 1}))
```

Printed output:

```text
22
```

**Method:** The steps of the Rust function `irfftn_scratch_len`, written in Go.

#### `Rfftn`

**In plain words:** Finds the frequencies of real samples in an array with several axes. The result is the half spectrum: the last of the axes has `n/2 + 1` bins. (Rust function `rfftn`.)

**Call:** `func Rfftn[T Float](x []T, shape, axes []int, norm Norm, out, scratch []Complex[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []T | unit of the samples | Real samples in row-major order. | finite; length is the product of shape |
| `shape` | []int | items | Length of each axis, first axis varies slowest. | each 1 to 2^32 - 1 |
| `axes` | []int | none | Axes to transform; the last one has the half spectrum. | at least one, in the shape, no repeat |
| `norm` | Norm | none | As in `Fft`. | - |
| `out` | []Complex[T] | unit of x | The half spectrum. | product of shape with the last axis halved |
| `scratch` | []Complex[T] | complex items | Work space. | at least `RfftnScratchLen(shape, axes)` items |

**Result:** `out`, the half spectrum. The values on the edges of the last axis are real.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*LengthError` | a slice has the wrong length | Give the right lengths. |
| `*InvalidInputError` | a value of x is not finite | Remove NaN and infinity. |
| `*InvalidInputError` | shape or axes is not valid: a length of 0, an axis not in the shape, a repeated axis, or no axis | Give a valid shape and axes. |
| `*OverflowError` | the shape is too large | Use a smaller shape. |

**Example:**

```go
x := []float64{1, 2, 3, 4, 5, 6, 7, 8}
shape, axes := []int{2, 4}, []int{0, 1}
out := make([]spectralcore.Complex[float64], 6)
scratch := make([]spectralcore.Complex[float64], spectralcore.RfftnScratchLen(shape, axes))
err := spectralcore.Rfftn(x, shape, axes, spectralcore.NormBackward, out, scratch)
for _, v := range out {
	fmt.Printf("%.4f%+.4fi\n", v.Re, v.Im)
}
fmt.Println(err)
```

Printed output:

```text
36.0000+0.0000i
-4.0000+4.0000i
-4.0000+0.0000i
-16.0000+0.0000i
0.0000+0.0000i
0.0000+0.0000i
<nil>
```

**Method:** The steps of the Rust function `rfftn`, written in Go.

#### `RfftnU`

**In plain words:** Like `Rfftn`, and it also gives the variance of each bin. (Rust function `rfftn_u`.)

**Call:** `func RfftnU[T Float](x, stdDev []T, shape, axes []int, norm Norm, out []Complex[T], variance []ComplexVariance[T], scratch []Complex[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []T | unit of the samples | Real samples in row-major order. | finite |
| `stdDev` | []T | unit of x | One uncertainty for all samples, or one for each. | finite, not negative |
| `shape, axes, norm, scratch` | as in `Rfftn` | - | As in `Rfftn`. | - |
| `out` | []Complex[T] | unit of x | The half spectrum. | as in `Rfftn` |
| `variance` | []ComplexVariance[T] | square of the unit of x | Variance of the real part, of the imaginary part, and their covariance. | same length as out |

**Result:** `out` and `variance`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*LengthError` | a slice has the wrong length | Give the right lengths. |
| `*InvalidInputError` | a value of x is not finite | Remove NaN and infinity. |
| `*InvalidInputError` | shape or axes is not valid: a length of 0, an axis not in the shape, a repeated axis, or no axis | Give a valid shape and axes. |
| `*InvalidInputError` | stdDev has a value that is not finite or is negative | Give finite, nonnegative values. |
| `*OverflowError` | the shape is too large | Use a smaller shape. |

**Example:**

```go
x := []float64{1, 2, 3, 4, 5, 6, 7, 8}
shape, axes := []int{2, 4}, []int{0, 1}
out := make([]spectralcore.Complex[float64], 6)
variance := make([]spectralcore.ComplexVariance[float64], 6)
scratch := make([]spectralcore.Complex[float64], spectralcore.RfftnScratchLen(shape, axes))
err := spectralcore.RfftnU(x, []float64{0.5}, shape, axes, spectralcore.NormBackward, out, variance, scratch)
fmt.Printf("%.4f %.4f %.4f\n", variance[0].Re, variance[0].Im, variance[1].Re)
fmt.Println(err)
```

Printed output:

```text
2.0000 0.0000 1.0000
<nil>
```

**Method:** The steps of the Rust function `rfftn_u`, written in Go.

#### `Irfftn`

**In plain words:** Goes back from the half spectrum of `Rfftn` to the real array. (Rust function `irfftn`.)

**Call:** `func Irfftn[T Float](x []Complex[T], shape, axes []int, norm Norm, out []T, scratch []Complex[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []Complex[T] | unit of the samples | The half spectrum in row-major order. | finite; as long as the out of `Rfftn` |
| `shape` | []int | items | Length of each axis, first axis varies slowest. | each 1 to 2^32 - 1 |
| `axes` | []int | none | Axes to transform; the last one has the half spectrum. | at least one, in the shape, no repeat |
| `norm` | Norm | none | As in `Fft`. | - |
| `out` | []T | unit of x | The real array. | length is the product of shape |
| `scratch` | []Complex[T] | complex items | Work space. | at least `IrfftnScratchLen(shape, axes)` items |

**Result:** `out`, real numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*LengthError` | a slice has the wrong length | Give the right lengths. |
| `*InvalidInputError` | a value of x is not finite | Remove NaN and infinity. |
| `*InvalidInputError` | shape or axes is not valid: a length of 0, an axis not in the shape, a repeated axis, or no axis | Give a valid shape and axes. |
| `*OverflowError` | the shape is too large | Use a smaller shape. |

**Example:**

```go
x := []float64{1, 2, 3, 4, 5, 6, 7, 8}
shape, axes := []int{2, 4}, []int{0, 1}
half := make([]spectralcore.Complex[float64], 6)
back := make([]float64, 8)
scratch := make([]spectralcore.Complex[float64], spectralcore.IrfftnScratchLen(shape, axes))
_ = spectralcore.Rfftn(x, shape, axes, spectralcore.NormBackward, half, scratch)
err := spectralcore.Irfftn(half, shape, axes, spectralcore.NormBackward, back, scratch)
fmt.Printf("%.4f\n", back)
fmt.Println(err)
```

Printed output:

```text
[1.0000 2.0000 3.0000 4.0000 5.0000 6.0000 7.0000 8.0000]
<nil>
```

**Method:** The steps of the Rust function `irfftn`, written in Go.

#### `IrfftnU`

**In plain words:** Like `Irfftn`, and it also gives the standard uncertainty of each sample. (Rust function `irfftn_u`.)

**Call:** `func IrfftnU[T Float](x, stdDev []Complex[T], shape, axes []int, norm Norm, out, outStdDev []T, scratch []Complex[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []Complex[T] | unit of the samples | The half spectrum. | finite |
| `stdDev` | []Complex[T] | unit of x | One uncertainty for all items, or one for each. The real part is for the real part of x, the imaginary part for the imaginary part. | finite, not negative |
| `shape, axes, norm, scratch` | as in `Irfftn` | - | As in `Irfftn`. | - |
| `out` | []T | unit of x | The real array. | as in `Irfftn` |
| `outStdDev` | []T | unit of x | The standard uncertainty of each sample. | same length as out |

**Result:** `out` and `outStdDev`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*LengthError` | a slice has the wrong length | Give the right lengths. |
| `*InvalidInputError` | a value of x is not finite | Remove NaN and infinity. |
| `*InvalidInputError` | shape or axes is not valid: a length of 0, an axis not in the shape, a repeated axis, or no axis | Give a valid shape and axes. |
| `*InvalidInputError` | stdDev has a value that is not finite or is negative | Give finite, nonnegative values. |
| `*OverflowError` | the shape is too large | Use a smaller shape. |

**Example:**

```go
x := []float64{1, 2, 3, 4, 5, 6, 7, 8}
shape, axes := []int{2, 4}, []int{0, 1}
half := make([]spectralcore.Complex[float64], 6)
back, backStd := make([]float64, 8), make([]float64, 8)
scratch := make([]spectralcore.Complex[float64], spectralcore.IrfftnScratchLen(shape, axes))
_ = spectralcore.Rfftn(x, shape, axes, spectralcore.NormBackward, half, scratch)
std := []spectralcore.Complex[float64]{spectralcore.NewComplex(0.5, 0.5)}
err := spectralcore.IrfftnU(half, std, shape, axes, spectralcore.NormBackward, back, backStd, scratch)
fmt.Printf("%.4f\n", backStd)
fmt.Println(err)
```

Printed output:

```text
[0.2165 0.2165 0.2165 0.2165 0.2165 0.2165 0.2165 0.2165]
<nil>
```

**Method:** The steps of the Rust function `irfftn_u`, written in Go.

#### `RealTransform` with types V to VIII

**In plain words:** Computes a cosine or sine transform of type V to VIII with `RealTransform`. These types use the defining sum, so the cost is `n*n` and they need no scratch: pass `nil`. `RealScratchLen` gives 0, and `InverseRealTransform` and `RealTransformU` take the same kinds. (Rust function `real_transform`.)

**Call:** `func RealTransform[T Float](x []T, kind RealKind, norm Norm, out []T, scratch []Complex[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []T | unit of the samples | Real samples. | finite; at least 1 |
| `kind` | RealKind | none | `RealKindDct5` to `RealKindDct8`, `RealKindDst5` to `RealKindDst8`. | - |
| `norm` | Norm | none | `NormBackward` has no scale, `NormForward` scales by `4/M` in one direction, `NormOrtho` scales both directions by `2/sqrt(M)`. | - |
| `out` | []T | unit of x | The result. | same length as x |
| `scratch` | []Complex[T] | complex items | Not used for these types. | may be nil |

**Result:** `out`, real numbers.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*LengthError` | a slice has the wrong length | Give the right lengths. |
| `*InvalidInputError` | a value of x is not finite | Remove NaN and infinity. |

**Example:**

```go
x := []float64{1, 2, 3, 4}
out := make([]float64, 4)
err := spectralcore.RealTransform(x, spectralcore.RealKindDct5, spectralcore.NormBackward, out, nil)
fmt.Printf("%.4f\n", out)
fmt.Println(err)
```

Printed output:

```text
[10.0000 -2.0245 0.3460 0.1784]
<nil>
```

**Method:** The steps of the Rust function `real_transform`, written in Go.

#### `Hartley`

**In plain words:** Computes the discrete Hartley transform of real samples. The result is real. (Rust function `hartley`.)

**Call:** `func Hartley[T Float](x []T, norm Norm, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []T | unit of the samples | Real samples. | finite; at least 1 |
| `norm` | Norm | none | `NormBackward` has no scale, `NormForward` divides by n, `NormOrtho` divides by sqrt(n). | - |
| `out` | []T | unit of x | The result. | same length as x |

**Result:** `out`: for each k, the sum of `x[j] * (cos(2 pi j k / n) + sin(2 pi j k / n))`, scaled. The cost is `n*n`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*LengthError` | a slice has the wrong length | Give the right lengths. |
| `*InvalidInputError` | a value of x is not finite | Remove NaN and infinity. |

**Example:**

```go
out := make([]float64, 4)
err := spectralcore.Hartley([]float64{1, 2, 3, 4}, spectralcore.NormBackward, out)
fmt.Printf("%.4f\n", out)
fmt.Println(err)
```

Printed output:

```text
[10.0000 -4.0000 -2.0000 0.0000]
<nil>
```

**Method:** The steps of the Rust function `hartley`, written in Go.

#### `InverseHartley`

**In plain words:** Goes back from the result of `Hartley` with the same `norm`. (Rust function `inverse_hartley`.)

**Call:** `func InverseHartley[T Float](x []T, norm Norm, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []T | unit of the coefficients | A Hartley result. | finite; at least 1 |
| `norm` | Norm | none | The `norm` of the forward call. | - |
| `out` | []T | unit of x | The samples. | same length as x |

**Result:** `out`, the samples.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*LengthError` | a slice has the wrong length | Give the right lengths. |
| `*InvalidInputError` | a value of x is not finite | Remove NaN and infinity. |

**Example:**

```go
x := []float64{1, 2, 3, 4}
h, back := make([]float64, 4), make([]float64, 4)
_ = spectralcore.Hartley(x, spectralcore.NormBackward, h)
err := spectralcore.InverseHartley(h, spectralcore.NormBackward, back)
fmt.Printf("%.4f\n", back)
fmt.Println(err)
```

Printed output:

```text
[1.0000 2.0000 3.0000 4.0000]
<nil>
```

**Method:** The steps of the Rust function `inverse_hartley`, written in Go.

#### `HartleyU`

**In plain words:** Like `Hartley`, and it also gives the standard uncertainty of each coefficient. (Rust function `hartley_u`.)

**Call:** `func HartleyU[T Float](x, stdDev []T, norm Norm, out, stdOut []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []T | unit of the samples | Real samples. | finite; at least 1 |
| `stdDev` | []T | unit of x | One uncertainty for all samples, or one for each. | finite, not negative |
| `norm` | Norm | none | As in `Hartley`. | - |
| `out` | []T | unit of x | The result. | same length as x |
| `stdOut` | []T | unit of x | The standard uncertainty of each result. | same length as x |

**Result:** `out` and `stdOut`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*LengthError` | a slice has the wrong length | Give the right lengths. |
| `*InvalidInputError` | a value of x is not finite | Remove NaN and infinity. |
| `*InvalidInputError` | stdDev has a value that is not finite or is negative | Give finite, nonnegative values. |

**Example:**

```go
out, std := make([]float64, 4), make([]float64, 4)
err := spectralcore.HartleyU([]float64{1, 2, 3, 4}, []float64{0.5}, spectralcore.NormBackward, out, std)
fmt.Printf("%.4f\n", std)
fmt.Println(err)
```

Printed output:

```text
[1.0000 1.0000 1.0000 1.0000]
<nil>
```

**Method:** The steps of the Rust function `hartley_u`, written in Go.

#### `Mdct`

**In plain words:** Turns a block of `2N` samples into `N` coefficients with a window (modified discrete cosine transform). (Rust function `mdct`.)

**Call:** `func Mdct[T Float](x, window, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []T | unit of the samples | One block. | finite; even length, not zero |
| `window` | []T | none | The window. A Princen-Bradley window (`w[n]^2 + w[n+N]^2 = 1`) lets the blocks of `Imdct` add up to the signal. | finite; same length as x |
| `out` | []T | unit of x | The `N` coefficients. | length is half the length of x |

**Result:** `out`: for each k, the sum of `window[n] * x[n] * cos(pi/N * (n + 1/2 + N/2) * (k + 1/2))`. The cost is `N*N`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*LengthError` | a slice has the wrong length | Give the right lengths. |
| `*InvalidInputError` | x has zero or odd length, or a value of x or window is not finite | Give an even length and finite values. |
| `*OverflowError` | the shape is too large | Use a smaller shape. |

**Example:**

```go
x := []float64{1, 2, 3, 4}
window := []float64{0.3826834324, 0.9238795325, 0.9238795325, 0.3826834324}
out := make([]float64, 2)
err := spectralcore.Mdct(x, window, out)
fmt.Printf("%.4f\n", out)
fmt.Println(err)
```

Printed output:

```text
[-4.5355 -0.2929]
<nil>
```

**Method:** The steps of the Rust function `mdct`, written in Go.

#### `Imdct`

**In plain words:** Turns `N` coefficients into a block of `2N` samples. Add the blocks with an overlap of `N` to get the signal back. (Rust function `imdct`.)

**Call:** `func Imdct[T Float](x, window, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []T | unit of the coefficients | The `N` coefficients. | finite; at least 1 |
| `window` | []T | none | The window. | finite; length 2N |
| `out` | []T | unit of x | The block. | length 2N |

**Result:** `out`: for each n, `2/N * window[n]` times the sum of `x[k] * cos(pi/N * (n + 1/2 + N/2) * (k + 1/2))`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*LengthError` | a slice has the wrong length | Give the right lengths. |
| `*InvalidInputError` | x is empty, or a value of x or window is not finite | Give a non-empty list of finite values. |
| `*OverflowError` | the shape is too large | Use a smaller shape. |

**Example:**

```go
window := []float64{0.3826834324, 0.9238795325, 0.9238795325, 0.3826834324}
out := make([]float64, 4)
err := spectralcore.Imdct([]float64{1, -1}, window, out)
fmt.Printf("%.4f\n", out)
fmt.Println(err)
```

Printed output:

```text
[0.5000 -1.2071 -0.5000 -0.2071]
<nil>
```

**Method:** The steps of the Rust function `imdct`, written in Go.

#### `WalshHadamard`

**In plain words:** Computes the Walsh-Hadamard transform of real samples, in natural or sequency order. It uses only additions and subtractions. (Rust function `walsh_hadamard`.)

**Call:** `func WalshHadamard[T Float](x []T, order WalshOrder, norm Norm, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []T | unit of the samples | Real samples. | finite; length a power of two |
| `order` | WalshOrder | none | `WalshNatural` or `WalshSequency` (rows sorted by sign changes). | - |
| `norm` | Norm | none | `NormBackward` has no scale, `NormForward` divides by n, `NormOrtho` divides by sqrt(n). | - |
| `out` | []T | unit of x | The result. | same length as x |

**Result:** `out`: for each k, the sum of `(-1)^popcount(j AND k) * x[j]`, scaled. The cost is `n log n`.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*LengthError` | a slice has the wrong length | Give the right lengths. |
| `*InvalidInputError` | a value of x is not finite, or the length is not a power of two | Pad to a power of two; remove NaN and infinity. |

**Example:**

```go
out := make([]float64, 4)
err := spectralcore.WalshHadamard([]float64{1, 2, 3, 4}, spectralcore.WalshNatural, spectralcore.NormBackward, out)
fmt.Println(out, err)
```

Printed output:

```text
[10 -2 -4 0] <nil>
```

**Method:** The steps of the Rust function `walsh_hadamard`, written in Go.

#### `InverseWalshHadamard`

**In plain words:** Goes back from the result of `WalshHadamard` with the same `order` and `norm`. (Rust function `inverse_walsh_hadamard`.)

**Call:** `func InverseWalshHadamard[T Float](x []T, order WalshOrder, norm Norm, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | []T | unit of the coefficients | A Walsh-Hadamard result. | finite; length a power of two |
| `order` | WalshOrder | none | The `order` of the forward call. | - |
| `norm` | Norm | none | The `norm` of the forward call. | - |
| `out` | []T | unit of x | The samples. | same length as x |

**Result:** `out`, the samples.

**Errors:**

| Error | Cause | Fix |
|---|---|---|
| `*LengthError` | a slice has the wrong length | Give the right lengths. |
| `*InvalidInputError` | a value of x is not finite, or the length is not a power of two | Pad to a power of two; remove NaN and infinity. |

**Example:**

```go
x := []float64{1, 2, 3, 4}
w, back := make([]float64, 4), make([]float64, 4)
_ = spectralcore.WalshHadamard(x, spectralcore.WalshSequency, spectralcore.NormBackward, w)
err := spectralcore.InverseWalshHadamard(w, spectralcore.WalshSequency, spectralcore.NormBackward, back)
fmt.Println(w, back, err)
```

Printed output:

```text
[10 -4 0 -2] [1 2 3 4] <nil>
```

**Method:** The steps of the Rust function `inverse_walsh_hadamard`, written in Go.

### Forms with uncertainty that are not in Go yet

| Rust function | reason |
|---|---|
| `mdct_u` | the Go package has no function for `mdct_u`; it comes with its own task |
| `imdct_u` | the Go package has no function for `imdct_u`; it comes with its own task |
| `walsh_hadamard_u` | the Go package has no function for `walsh_hadamard_u`; it comes with its own task |
| `inverse_walsh_hadamard_u` | the Go package has no function for `inverse_walsh_hadamard_u`; it comes with its own task |

## Errors

Every function that can fail returns a Go `error`. There are 4 sentinels. Use `errors.Is` to test for a kind, and `errors.As` to read the details.

| Sentinel | Type | Rust variant | Fields | Text (as the Rust `Display`) |
|---|---|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `InvalidInput` | `Name`, `Reason` | `<Name>: <Reason>` |
| `ErrLength` | `*LengthError` | `Length` | `Name`, `Expected`, `Found` | `<Name>: length <Found>, expected <Expected>` |
| `ErrOverflow` | `*OverflowError` | `Overflow` | `Function` | `<Function>: the value does not fit` |
| `ErrWrite` | `*WriteError` | `Write` | none | `the writer reported an error` |

When a function returns an error from an input check, the output slices are unchanged, unless the function says other.

## Number types

`Float` is the type set `~float32 | ~float64`. `Complex[T]` has the fields `Re` and `Im`. `ComplexVariance[T]` has `Re`, `Im` and `Covariance`. `Polar[T]` has `Amplitude`, `AmplitudeStdDev`, `Phase` and `PhaseStdDev`. `Direction` is `DirectionForward` or `DirectionInverse`. `Norm` is `NormBackward`, `NormOrtho` or `NormForward`. `RealKind` is `RealKindDct1` to `RealKindDct4` and `RealKindDst1` to `RealKindDst4`. `AxisKind` is made with `NoAxis()`, `FourierAxis(direction)` or `RealAxis(kind)`.

| Rust item | Go item |
|---|---|
| `Complex<T>` | `Complex[T]` |
| `ComplexVariance<T>` | `ComplexVariance[T]` |
| `Polar<T>` | `Polar[T]` |
| `Direction` | `Direction` |
| `Norm` | `Norm` |
| `RealKind` | `RealKind` |
| `AxisKind` | `AxisKind` |
| `Error` | the 4 error types above |
| `f32`, `f64` | `float32`, `float64` through `Float` |

Units: an angle is in radians. A frequency is in cycles for each unit of the sample spacing. A variance is the square of the unit of the value.

## Accuracy

The Go functions take the steps of the Rust code. But the transcendental functions of the Go `math` package are not the `libm` algorithms of the Rust code, and Go computes the `float32` ones in `float64`. So a Go result can differ from the Rust result in the last bits. The Go results are not bit-identical to the Rust results. The Go tests hold every result within the tolerance of each fixture row, with the same bounds as the Rust tests.

A product that feeds a sum is written `T(x*y) + z` in the code. The conversion stops every architecture from fusing the product and the sum into one FMA (fused multiply-add) step, so the rounding is the same on every architecture.

## Release notes

The Go package is part 5 of 6 of the Go library. Parts 1 to 5 are done: every function of the Rust crate that the package covers, this page, and a checked example. Part 6, a package that uses cgo over the C library, is planned. The functions `rfftn`, `rfftn_u`, `irfftn`, `irfftn_u`, `rfftn_scratch_len` and `irfftn_scratch_len` of the Rust crate have no Go port yet.

## Help

Open an issue in the repository of the project. Give the call, the sizes of the slices, and the error text.

## Technical notes

The tests replay the fixture files (`tests/fixtures/values.tsv`) with the tolerance of each row. Run them from the `go/` folder:

```sh
cd go
gofumpt -l .
goimports -l .
go vet ./...
staticcheck ./...
golangci-lint run --config .golangci.yml ./...
go test -race ./...
```

`tools/gate.sh` runs these steps. It also does cross builds for linux/arm64, darwin/arm64, windows/amd64, js/wasm and big-endian linux/s390x (`GOOS` and `GOARCH` set, `go build ./...`).

---

[justanyone.com](https://justanyone.com)

<!-- user-page -->
