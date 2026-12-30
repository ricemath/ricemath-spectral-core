# Numbers with an uncertainty

A measured number is not exact. A sensor reads 2.0, but the true value can be 1.9 or 2.1. The size of this doubt is the uncertainty. This guide shows how to carry it through a Fourier transform.

## A plain call

A plain call takes samples and returns bins. It has no uncertainty. Its result does not change when you read this guide.

```rust
use ricemath_spectral_core::{Complex, Norm, fft_scratch_len, rfft};
let x = [1.0_f64, 2.0, 3.0, 4.0];
let mut plain = [Complex::ZERO; 3];
let mut scratch = vec![Complex::ZERO; fft_scratch_len(4)];
rfft(&x, Norm::Backward, &mut plain, &mut scratch)?;
```

## Without uncertainty nothing changes

Each function that takes an uncertainty has a twin with the suffix `_u`, for example `rfft` and `rfft_u`. The twin gives the same values as the plain function, bit for bit. It only adds the variance of each result. When you do not need the variance, call the plain function. Its output is the same as before.

## Which form this library has

This library takes an array of standard deviations beside the data. The array is called `std_dev`.

- `std_dev` is one standard uncertainty (one standard deviation) of a sample. It has the unit of the sample.
- It has one item for each sample, or one item for all samples.
- `std_dev` of 0 means that the sample is an exact number. Its variance is 0.
- A value that is negative or not finite is an error, and the outputs stay unchanged.

Use the `_u` form when your samples come from a measurement and you want the error of each bin. The result of a `_u` call is a list of variances. The variance is the square of the standard deviation. A variance has three parts: the real part, the imaginary part and their covariance.

## An example from daily work

Four readings of a sensor are 1, 2, 3 and 4. Each reading has a standard deviation of 0.5. The plain call and the call with uncertainty are side by side.

Rust:

```rust
use ricemath_spectral_core::{Complex, ComplexVariance, Norm, fft_scratch_len, rfft, rfft_u};
let x = [1.0_f64, 2.0, 3.0, 4.0];
let mut plain = [Complex::ZERO; 3];
let mut out = [Complex::ZERO; 3];
let mut variance = [ComplexVariance::ZERO; 3];
let mut scratch = vec![Complex::ZERO; fft_scratch_len(4)];
rfft(&x, Norm::Backward, &mut plain, &mut scratch)?;
rfft_u(&x, &[0.5], Norm::Backward, &mut out, &mut variance, &mut scratch)?;
```

Go:

```go
x := []float64{1, 2, 3, 4}
plain := make([]spectralcore.Complex[float64], 3)
out := make([]spectralcore.Complex[float64], 3)
variance := make([]spectralcore.ComplexVariance[float64], 3)
scratch := make([]spectralcore.Complex[float64], spectralcore.FftScratchLen(4))
err := spectralcore.Rfft(x, spectralcore.NormBackward, plain, scratch)
err = spectralcore.RfftU(x, []float64{0.5}, spectralcore.NormBackward, out, variance, scratch)
```

Both examples print, for each bin `k`, the lines `plain bin k: re im` and `uncertain bin k: re im var re im covariance`:

```text
plain bin 0: 10 0
uncertain bin 0: 10 0 var 1 0 0
plain bin 1: -2 2
uncertain bin 1: -2 2 var 0.5 0.5 0
plain bin 2: -2 0
uncertain bin 2: -2 0 var 1 0 0
```

The values of the plain and the uncertain call are equal. Bin 0 has the variance 1: it is the sum of 4 samples, each with the variance 0.25.

The gate runs both examples (`tests/guide_uncertainty.rs` and `go/guide_example_test.go`) and checks that this output is on the page.

## Warning and unavailable result

A `_u` call gives no warning in its output. It returns an error when an input is wrong. The error names `std_dev` or `variance`.

A result can also be unavailable. The function `polar` turns a bin and its variance into an amplitude and a phase. When the bin is zero within its uncertainty, the phase has no meaning, so `polar` returns an error that names `value`, with the reason "is zero within its uncertainty". Do not use a phase in this case.

## Inputs that depend on each other

The `_u` functions assume that the errors of two samples are independent. The two parts of one complex sample are independent too. When your errors depend on each other, the variance is not correct, and this library has no input for a covariance between samples.

The outputs do depend on each other. The real and the imaginary part of a bin share a covariance, and `polar` uses it. The mirror bins of a real transform are not independent copies.

## The method

A Fourier transform is a linear map. For a linear map the variance of each result is exact, with no approximation, when the errors of the inputs are independent. `polar` is different: it uses the propagation of uncertainty to first order. It is good when the uncertainty is small against the size of the bin.

## Exact and measured settings

The length, the direction and the `norm` of a call are exact. The samples and their `std_dev` are measured: they carry the doubt. The scale of `norm` applies to the variance as it applies to the values.
