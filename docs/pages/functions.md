# ricemath-spectral-core

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-core/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-core/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-core/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-core/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-core/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-core/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-core/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-core/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-core/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-core/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-core/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-core/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-core/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-spectral-core/blob/main/blood/README.md)

## In plain words

This library finds the frequencies that are hidden in a list of numbers, for example the tones in a recording or the repeat pattern in a measurement. It does this for lists of any length, and it can also tell you how sure you can be of each result.

**What you can do with it:**

- Find the frequencies in a list of complex samples: [fft](#fft). Use [rfft](#rfft) when the samples are real numbers, and [irfft](#irfft) to go back.
- Find the frequencies in an image or another array with several axes: [fftn](#fftn), or a different transform on each axis with [transform_axes](#transform_axes).
- Transform many rows of unequal length in one call: [fft_batch](#fft_batch).
- Compute a cosine or sine transform of types I to IV: [real_transform](#real_transform) and [inverse_real_transform](#inverse_real_transform).
- Get an uncertainty for each result, from the uncertainty of each sample: the `_u` forms, such as [fft_u](#fft_u) and [real_transform_u](#real_transform_u). The guide [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md) explains them.
- Turn a result and its uncertainty into an amplitude and a phase: [polar](#polar).
- Label and arrange a spectrum: [fftfreq](#fftfreq), [rfftfreq](#rfftfreq), [fftshift](#fftshift) and [ifftshift](#ifftshift).
- Find a good length for a fast transform: [next_fast_len](#next_fast_len).

**Who uses it:**

- Audio and vibration engineers find the tones in a signal with [fft](#fft) or [rfft](#rfft).
- Physicists and chemists put error bars on a measured spectrum with the `_u` functions, such as [fft_u](#fft_u).
- Signal and image engineers use the cosine transform ([real_transform](#real_transform)), the basis of many image and audio codecs.
- Analysts of detector images use [transform_axes](#transform_axes). The rustdoc of that function gives a jet image with the axes phi and eta as its example.
- Embedded developers need a transform with no heap memory: the library is <abbr title="Rust code that does not use the standard library. It can run on a small chip with no operating system">no_std</abbr> and allocates nothing.

**Main topics:**

- [Discrete Fourier transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform): turns `N` samples into `N` numbers, one for each frequency.
- [Fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform): a fast way to find that transform. The library uses [Cooley–Tukey](https://en.wikipedia.org/wiki/Cooley%E2%80%93Tukey_FFT_algorithm) steps for lengths with the factors 2, 3 and 5, and [Bluestein's method](https://en.wikipedia.org/wiki/Chirp_Z-transform) for all other lengths.
- [Discrete cosine transform](https://en.wikipedia.org/wiki/Discrete_cosine_transform) and [discrete sine transform](https://en.wikipedia.org/wiki/Discrete_sine_transform): real transforms of types I to IV, with the conventions of [SciPy](https://en.wikipedia.org/wiki/SciPy).
- [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): how the uncertainty of each sample becomes the uncertainty of each result. For a linear transform the result is exact.
- [Multidimensional transform](https://en.wikipedia.org/wiki/Multidimensional_transform): one transform along each axis of an array, with a different kind of transform on each axis if you want.
- [NumPy](https://en.wikipedia.org/wiki/NumPy) conventions: the same names for the three `norm` choices, the same bin order and the same frequency lists.

**A small example.** Four real samples go in, and three bins come out. These values are from the example in the rustdoc of [rfft](#rfft) and [irfft](#irfft).

```rust
use ricemath_spectral_core::{Complex, Norm, fft_scratch_len, rfft};
let x = [1.0, 2.0, 3.0, 4.0];
let mut out = [Complex::ZERO; 3];
let mut scratch = vec![Complex::ZERO; fft_scratch_len(4)];
rfft(&x, Norm::Backward, &mut out, &mut scratch)?;
// out[0] = 10, out[1] = -2 + 2i, out[2] = -2
```

![Four real samples 1, 2, 3 and 4 go through rfft and give three bins: 10, -2 plus 2i, and -2](../images/real-signal-bins.svg)

## Words to know

- **[Sample](https://en.wikipedia.org/wiki/Sampling_(signal_processing))**: one measured value of a [signal](https://en.wikipedia.org/wiki/Signal_(electrical_engineering)) at one time or place. A transform takes `N` samples.
- **Bin**: the slot of one frequency in the result. Bin `k` of `N` samples belongs to the frequency `k / (N × spacing)` for the lower half of the bins. The upper half has negative frequencies. See [fftfreq](#fftfreq).
- **[Spectrum](https://en.wikipedia.org/wiki/Frequency_spectrum)**: all the bins together. It shows how much of each frequency the signal has.
- **[Complex number](https://en.wikipedia.org/wiki/Complex_number)**: a number `re + i im` with a real part and an imaginary part. The type `Complex` holds the two parts.
- **[Amplitude](https://en.wikipedia.org/wiki/Amplitude) and [phase](https://en.wikipedia.org/wiki/Phase_(waves))**: the size and the angle of a complex result. [polar](#polar) gives them.
- **[Standard uncertainty](https://en.wikipedia.org/wiki/Measurement_uncertainty)**: the size of the error of a measured value. `std_dev` holds one for each sample.
- **[Variance](https://en.wikipedia.org/wiki/Variance) and [covariance](https://en.wikipedia.org/wiki/Covariance)**: the square of the uncertainty, and how two errors move together. `ComplexVariance` holds the variance of the real part, the variance of the imaginary part and their covariance.
- **Norm**: which direction has the scale factor. `Backward` puts `1 / N` on the inverse, `Forward` puts it on the forward transform, and `Ortho` puts `1 / sqrt(N)` on both. The names are those of [NumPy](https://en.wikipedia.org/wiki/NumPy).
- **<abbr title="A slice of work space that the caller gives to a function, because the library allocates no memory">Scratch</abbr>**: the work space that you give to a function. The `_scratch_len` functions tell its size.
- **Radix steps ([Cooley–Tukey](https://en.wikipedia.org/wiki/Cooley%E2%80%93Tukey_FFT_algorithm))**: the fast method for lengths with only the factors 2, 3 and 5.
- **[Bluestein's method](https://en.wikipedia.org/wiki/Chirp_Z-transform)**: the method for every other length. It needs more scratch.
- **[Orthogonal matrix](https://en.wikipedia.org/wiki/Orthogonal_matrix)**: a transform that keeps lengths. The `Ortho` norm makes the cosine and sine transforms of this kind.
- **<abbr title="The array is one flat slice; the last index changes fastest">C order</abbr>**: how an array with several axes sits in a slice (also called [row-major order](https://en.wikipedia.org/wiki/Row-_and_column-major_order)). `shape` gives the length of each axis.
- **<abbr title="Every platform gives the same bits, because all float functions come from the libm crate">Bit-identical</abbr>**: the same result bit for bit on every platform. The only dependency is `libm`.
- **[f32](https://en.wikipedia.org/wiki/Single-precision_floating-point_format) and [f64](https://en.wikipedia.org/wiki/Double-precision_floating-point_format)**: the two float types that the library accepts, through the trait `Float`.
- **[Nyquist frequency](https://en.wikipedia.org/wiki/Nyquist_frequency)**: the highest frequency that the samples can show, half of the sample rate. With `N` samples it is bin `N / 2`.

## How the parts fit together

The usual order of calls is: pick a length, size the scratch, transform, then label the bins.

![A flow diagram: pick a length, size the scratch buffer, call one transform, then label and arrange the output](../images/call-map.svg)

- **Plain definition and uncertainty.** [dft_direct](#dft_direct) adds up the definition term by term. It is slow, so use it for short inputs or to check a fast method. [polar](#polar) reads a result and its variance as amplitude and phase.
- **Fourier transforms of any length.** [fft](#fft) is the main function. [rfft](#rfft) is the form for real samples and [irfft](#irfft) goes back. Call [fft_scratch_len](#fft_scratch_len) first for the scratch. [next_fast_len](#next_fast_len) shows the next length with only the factors 2, 3 and 5.
- **Cosine and sine transforms.** [real_transform](#real_transform) takes real samples and a `RealKind`. [inverse_real_transform](#inverse_real_transform) goes back. Call [real_scratch_len](#real_scratch_len) first.
- **Arrays with several axes.** [fftn](#fftn) runs the Fourier transform along the axes that you choose. [transform_axes](#transform_axes) lets each axis have its own transform. [fft_batch](#fft_batch) is for rows of unequal length. Each has a `_scratch_len` function.
- **Frequencies and shifts.** [fftfreq](#fftfreq) and [rfftfreq](#rfftfreq) list the frequency of each bin. [fftshift](#fftshift) puts the zero frequency in the middle; [ifftshift](#ifftshift) undoes it.
- **Uncertainty.** Every transform has a `_u` form: [dft_direct_u](#dft_direct_u), [fft_u](#fft_u), [rfft_u](#rfft_u), [irfft_u](#irfft_u), [real_transform_u](#real_transform_u), [fftn_u](#fftn_u), [transform_axes_u](#transform_axes_u) and [fft_batch_u](#fft_batch_u). The values are the same bits as the plain form.

![Two rows of five boxes: the order of the output of fft for 5 samples, and the same values after fftshift](../images/frequency-order.svg)

## Types

- `Complex<T>`: a number with the fields `re` and `im`. `Complex::ZERO` is 0 and `Complex::new(re, im)` builds one.
- `ComplexVariance<T>`: the fields `re`, `im` and `covariance`.
- `Polar<T>`: the fields `amplitude`, `amplitude_std_dev`, `phase` (radians, from `-pi` to `pi`) and `phase_std_dev`.
- `Direction`: `Forward` has the kernel `e^(-2 pi i n k / N)`; `Inverse` has `e^(2 pi i n k / N)`.
- `Norm`: `Backward`, `Ortho` and `Forward`, as in Words to know.
- `RealKind`: `Dct1` to `Dct4` and `Dst1` to `Dst4`.
- `AxisKind`: `None`, `Fourier(Direction)` or `Real(RealKind)`; one for each axis in [transform_axes](#transform_axes).
- `Float`: the sealed trait for `f32` and `f64`.
- `Error`: `InvalidInput { name, reason }`, `Length { name, expected, found }`, `Overflow { function }` and `Write`.

## Number types

A function `name` takes `f64`. The `name_f32` form takes `f32` and rounds once. The `name_u` form takes measured numbers. The `name_ratio` form takes integers or exact ratios.

For example, with backward normalization, `rfft` on `[1, 2, 3, 4]`, the `f32` form on `[1_f32, 2, 3, 4]`, `rfft_u` with zero standard deviations, and `rfft_ratio` on `[1_i64, 2, 3, 4]` each give `[10+0i, -2+2i, -2+0i]`. A ratio result is exact when the function has a supported formula made from exact arithmetic. Its formula is listed in the number-form table. Otherwise, the input ratios round once to `f64` before the function runs. Fourier results use sine and cosine. A 64-bit integer that `f64` cannot hold gives an error. The complete list is `docs/number-forms.tsv`.

## Plain definition and uncertainty

### dft_direct

**In plain words:** Finds the frequencies in a list of complex samples by the plain definition. Use it for short lists, or to check a fast method.

**Inputs:** `x`: the complex samples, from 1 to 2^32 - 1 items, all finite. `direction`: `Forward` or `Inverse`. `norm`: `Backward`, `Ortho` or `Forward`. `out`: a slice of the same length as `x`.

**Result:** `out[k]` is the scaled sum of `x[n]` times `e^(-+2 pi i n k / N)` for each `k`. `out` holds `N` complex bins.

**It fails when:** `x` is empty or has more than 2^32 - 1 items, `out` has another length than `x`, or `x` is not finite. `out` is then unchanged.

**Method:** The defining sum, with `N × N` work.

**More detail:** Each output is the sum of all samples, each rotated by an angle that depends on the bin number. The factor `c` comes from `norm`. The work grows with the square of `N`, so use [fft](#fft) for long lists. This function is the reference that the fast methods are checked against. The method is the [discrete Fourier transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform).

**How it fits:** [fft](#fft) gives the same result much faster. [dft_direct_u](#dft_direct_u) adds uncertainties.

**Sources:** method in docs/methods/dft.md#dft_direct.

### dft_direct_u

**In plain words:** Does the work of [dft_direct](#dft_direct) and also gives the uncertainty of each result. Use it when the samples have measurement errors.

**Inputs:** `x`, `direction`, `norm` and `out` as for [dft_direct](#dft_direct). `std_dev`: one `Complex` for each sample, or one for all samples: the standard uncertainty of the real part and of the imaginary part. Each value is finite and not negative. `variance`: a slice of `ComplexVariance` with the length of `x`.

**Result:** `out` has the same bits as the result of [dft_direct](#dft_direct). `variance[k]` holds the variance of the real part, the variance of the imaginary part and their covariance for bin `k`.

**It fails when:** [dft_direct](#dft_direct) fails, `std_dev` has a wrong length or a value that is negative or not finite, or `variance` has a wrong length. The outputs are then unchanged.

**Method:** The sum of the squared kernel times the variances, direct, because the errors of two samples are independent.

**More detail:** The transform is linear, so the variances are exact, not an approximation. Each variance is the sum over the samples of the square of the kernel times the square of the sample uncertainty. The errors of two samples, and of the two parts of one sample, are independent. This is the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) for a linear map. A `std_dev` of zeros gives variances of zero.

**How it fits:** [fft_u](#fft_u) does the same with a fast method. [polar](#polar) turns `out[k]` and `variance[k]` into an amplitude and a phase.

**Sources:** same as `dft_direct`.

### polar

**In plain words:** Turns a complex result and its variance into an amplitude and a phase, each with an uncertainty. Use it to read a bin as a size and an angle.

**Inputs:** `value`: a finite `Complex`. `variance`: a `ComplexVariance` with finite values, where the two variances are not negative.

**Result:** A `Polar` with `amplitude`, `amplitude_std_dev`, `phase` in radians from `-pi` to `pi`, and `phase_std_dev` in radians. For `3 + 4i` with variances `0.01` and covariance `0`, the amplitude is 5 and its standard uncertainty is 0.1.

**It fails when:** `value` or `variance` is not finite, a variance is negative, or `value` is zero within its uncertainty: its squared amplitude is not above the largest variance in any direction, so the phase has no meaning. The error is `InvalidInput`.

**Method:** The first derivative of amplitude and phase with respect to the two parts.

**More detail:** A phase is meaningless when the value lies inside its own error cloud. The function checks this and gives an error instead of a number. The uncertainty of the amplitude is the uncertainty along the direction of `value`. The uncertainty of the phase is the uncertainty across that direction, divided by the amplitude. The method is the first-order [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) in [polar coordinates](https://en.wikipedia.org/wiki/Polar_coordinate_system).

**How it fits:** Feed it one bin of `out` and `variance` from [fft_u](#fft_u), [dft_direct_u](#dft_direct_u) or [rfft_u](#rfft_u).

**Sources:** method in docs/methods/uncertainty.md#polar; in the gap list: no source named; the first-order propagation is not derived here.

## Fourier transforms of any length

### fft_scratch_len

**In plain words:** Tells how long the `scratch` slice must be for [fft](#fft), [rfft](#rfft), [irfft](#irfft) and their `_u` forms.

**Inputs:** `n`: the number of samples.

**Result:** `n` items for the result, plus `n` items for a table of roots when `n` has only the factors 2, 3 and 5. Other lengths use the work of Bluestein's method instead. For 8 the result is 16. For 7 it is more than 7. The value saturates at `usize::MAX` when it does not fit.

**It fails when:** It never fails.

**Method:** A count from the length and its factors.

**More detail:** A length with only the factors 2, 3 and 5 keeps one table of its roots in the extra space, so each step reads a root and does not compute it. Any other length uses a power of two that is long enough for a convolution, three buffers of that size, and one table of roots of that size. The function does all this arithmetic for you.

**How it fits:** Call it before [fft](#fft), [rfft](#rfft) or [irfft](#irfft). [next_fast_len](#next_fast_len) shows the lengths that need no extra work.

**Sources:** method in docs/methods/fourier.md#fft_scratch_len.

### next_fast_len

**In plain words:** Finds the next length, not below `n`, that a fast transform likes best.

**Inputs:** `n`: a length of at least 1.

**Result:** The smallest product of 2, 3 and 5 that is not below `n`. For 13 it is 15; for 1025 it is 1080.

**It fails when:** `n` is 0 (`InvalidInput` naming `n`), or the result does not fit in `usize` (`Overflow`).

**Method:** A search over the products of powers of 2, 3 and 5.

**More detail:** A length with only the factors 2, 3 and 5 uses the fast radix steps of [fft](#fft). Other lengths use [Bluestein's method](https://en.wikipedia.org/wiki/Chirp_Z-transform), which needs more scratch. If you can pad your data with zeros, this length is a good target. The padded transform has other bins than the unpadded one.

**How it fits:** The result is a good `n` for [fft](#fft) and [fft_scratch_len](#fft_scratch_len).

**Sources:** method in docs/methods/fourier.md#next_fast_len.

### fft

**In plain words:** Finds which frequencies a list of complex samples contains, for a list of any length. This is the main Fourier transform of the library.

**Inputs:** `x`: the complex samples, from 1 to 2^32 - 1 items, all finite. `direction`: `Forward` or `Inverse`. `norm`: `Backward`, `Ortho` or `Forward`. `out`: a slice with the length of `x`. `scratch`: a slice of at least [fft_scratch_len](#fft_scratch_len)`(x.len())` items.

**Result:** `out[k]` is the scaled sum of `x[j]` times `e^(-+2 pi i j k / N)`. For `[1, 2, 4]` with `Forward` and `Backward`, `out[0]` is 7.

**It fails when:** `x` is empty or has more than 2^32 - 1 items, `out` has another length than `x`, `scratch` is too short (`Length`), or a value of `x` is not finite (`InvalidInput` naming `x`). `out` is then unchanged.

**Method:** Radix steps for lengths with the factors 2, 3 and 5, and Bluestein's method for other lengths.

**More detail:** Bin `k` tells how much of the frequency `k / N` cycles per sample the list contains. The numbers are those of NumPy `fft`. The product `j k` is reduced modulo `N` before each angle is made, and all float functions come from `libm`, so the result is the same bits on every platform. The fast method is the [fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform): [Cooley–Tukey](https://en.wikipedia.org/wiki/Cooley%E2%80%93Tukey_FFT_algorithm) steps for lengths with the factors 2, 3 and 5, and [Bluestein's method](https://en.wikipedia.org/wiki/Chirp_Z-transform) otherwise.

**How it fits:** [rfft](#rfft) is the form for real samples. [fft_u](#fft_u) adds uncertainties. [fftn](#fftn) works on several axes and [fft_batch](#fft_batch) on rows of unequal length. [dft_direct](#dft_direct) is the slow reference.

**Sources:** method in docs/methods/fourier.md#fft; cooley1965 (not read, algorithm); bluestein1970 (not read, algorithm); numpy-fft (not read, see-also); in the gap list: only a paper that nobody read here (cooley1965, bluestein1970); no derivation.

### fft_u

**In plain words:** Does the work of [fft](#fft) and also gives the variance of each result. Use it when the samples have measurement errors.

**Inputs:** `x`, `direction`, `norm`, `out` and `scratch` as for [fft](#fft). `std_dev`: one `Complex` for each sample, or one for all samples (real and imaginary part), finite and not negative. `variance`: a slice of `ComplexVariance` with the length of `x`.

**Result:** `out` has the same bits as the result of [fft](#fft). `variance[k]` is exact. For `x = [1, 2]` with `std_dev = [3, 4]` and `Backward`, `variance[0].re` is 25.

**It fails when:** [fft](#fft) fails, `std_dev` or `variance` has a wrong length, or a value of `std_dev` is negative or not finite. The outputs are then unchanged.

**Method:** One more transform: the squares of the kernel are a kernel at twice the frequency.

**More detail:** The transform is linear, so the variance of each bin is a sum of squares of kernel values times the squares of sample uncertainties. The sum of the squares of a Fourier kernel is again a Fourier kernel, at twice the frequency. So one more fast transform gives all variances, with no `N × N` sum. The errors of two samples are independent. The rule is the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** [polar](#polar) turns a bin and its variance into amplitude and phase. [rfft_u](#rfft_u) is the form for real samples. [dft_direct_u](#dft_direct_u) is the slow reference.

**Sources:** same as `fft`; in the gap list: same-as fft, which is not complete.

### rfft

**In plain words:** Finds the frequencies in a list of real samples, such as sensor readings. It gives only the bins from frequency 0 up, because the other bins mirror them.

**Inputs:** `x`: the real samples, from 1 to 2^32 - 1 items, all finite. `norm`: `Backward`, `Ortho` or `Forward`. `out`: a slice of `x.len() / 2 + 1` complex items. `scratch`: at least [fft_scratch_len](#fft_scratch_len)`(x.len())` items.

**Result:** The `N / 2 + 1` bins from frequency 0 up. The imaginary part of bin 0, and of bin `N / 2` for an even `N`, is 0. For `[1, 2, 3, 4]` with `Backward`, bin 0 is 10 and bin 2 is -2.

**It fails when:** `x` is empty or has more than 2^32 - 1 items, `out` does not have `x.len() / 2 + 1` items, `scratch` is too short (`Length`), or a value of `x` is not finite (`InvalidInput` naming `x`). `out` is then unchanged.

**Method:** The Fourier transform of the samples, with the mirror half left out.

**More detail:** The Fourier transform of a real signal has a symmetry: bin `N - k` is the complex conjugate of bin `k`. So half of the bins carry all the information, and `rfft` returns only that half. The conventions are those of NumPy `rfft`. The top bin, for an even `N`, is the [Nyquist frequency](https://en.wikipedia.org/wiki/Nyquist_frequency).

**How it fits:** [irfft](#irfft) goes back to the samples. [rfftfreq](#rfftfreq) gives the frequency of each bin. [fft](#fft) takes complex samples and returns all `N` bins. [rfft_u](#rfft_u) adds uncertainties.

**Sources:** method in docs/methods/fourier.md#rfft; numpy-fft (not read, see-also); in the gap list: only the numpy documentation, not read.

### rfft_u

**In plain words:** Does the work of [rfft](#rfft) and also gives the variance of each bin. Use it when the real samples have measurement errors.

**Inputs:** `x`, `norm`, `out` and `scratch` as for [rfft](#rfft). `std_dev`: one real value for each sample, or one for all samples, finite and not negative. `variance`: a slice of `ComplexVariance` with `x.len() / 2 + 1` items.

**Result:** `out` has the same bits as the result of [rfft](#rfft). `variance` has one item for each bin and is exact. For `x = [1, 2]` and `std_dev = [0.5]`, `variance[0].re` is 0.5.

**It fails when:** [rfft](#rfft) fails, `std_dev` or `variance` has a wrong length, or a value of `std_dev` is negative or not finite. The outputs are then unchanged.

**Method:** The rule of [fft_u](#fft_u) on the real samples.

**More detail:** The errors of two samples are independent. Each bin is a linear sum of the samples, so its variance follows from the sum of squares and is exact. The variance of the real part, of the imaginary part and their covariance are all given for each bin.

**How it fits:** [fft_u](#fft_u) is the form for complex samples. [polar](#polar) reads a bin as amplitude and phase. [irfft_u](#irfft_u) carries uncertainty back to the samples.

**Sources:** same as `rfft`; in the gap list: same-as rfft, which is not complete.

### irfft

**In plain words:** Goes back from the bins of [rfft](#rfft) to the real samples.

**Inputs:** `x`: `N / 2 + 1` complex bins, all finite, where `N` is `out.len()`. `norm`: `Backward`, `Ortho` or `Forward`. `out`: a slice of `N` real items, from 1 to 2^32 - 1. `scratch`: at least [fft_scratch_len](#fft_scratch_len)`(N)` items.

**Result:** The `N` real samples. For bins `[10, -2 + 2i, -2]`, `Backward` and `N = 4` the result is `[1, 2, 3, 4]`.

**It fails when:** `out` is empty or has more than 2^32 - 1 items, `x` does not have `out.len() / 2 + 1` items, `scratch` is too short (`Length`), or a value of `x` is not finite (`InvalidInput` naming `x`). `out` is then unchanged.

**Method:** The inverse transform of the whole spectrum, built from its half by the symmetry of a real signal.

**More detail:** For an even `N`, the last bin counts one time and its imaginary part is not used. Nor is the imaginary part of bin 0. The result is real by construction. Since `N` cannot follow from the number of bins alone (both `2m - 2` and `2m - 1` samples give `m` bins), the length of `out` sets `N`.

**How it fits:** It undoes [rfft](#rfft) when `norm` is the same in both calls. [rfftfreq](#rfftfreq) gives the frequency of each input bin. [irfft_u](#irfft_u) adds uncertainties.

**Sources:** method in docs/methods/fourier.md#irfft; numpy-fft (not read, see-also); in the gap list: only the numpy documentation, not read.

### irfft_u

**In plain words:** Does the work of [irfft](#irfft) and also gives the standard uncertainty of each sample. Use it when the bins have errors.

**Inputs:** `x`, `norm`, `out` and `scratch` as for [irfft](#irfft). `std_dev`: one `Complex` for each bin, or one for all bins, finite and not negative. `out_std_dev`: a slice with the length of `out`.

**Result:** `out` has the same bits as the result of [irfft](#irfft). `out_std_dev` holds the exact standard uncertainty of each sample. For bins `[2, 1]`, `std_dev = [0.5]` and `Forward`, `out[0]` is 3 and `out_std_dev[0]` is the square root of 0.5.

**It fails when:** [irfft](#irfft) fails, `std_dev` or `out_std_dev` has a wrong length, or a value of `std_dev` is negative or not finite. The outputs are then unchanged.

**Method:** The rule of [fft_u](#fft_u) for the inverse transform of the whole spectrum.

**More detail:** The errors of the bins are independent, as you give them. The mirror bins of the whole spectrum are not independent copies, and the function takes this into account. The result is the exact standard uncertainty of each real sample.

**How it fits:** [rfft_u](#rfft_u) is the matching forward function. [irfft](#irfft) gives the same samples without uncertainties.

**Sources:** same as `irfft`; in the gap list: same-as irfft, which is not complete.

## Cosine and sine transforms

### real_scratch_len

**In plain words:** Tells how long the `scratch` slice must be for the real transform functions.

**Inputs:** `n`: the number of samples. `kind`: a `RealKind`.

**Result:** The number of complex items of scratch. For 4 samples of `Dct2` it is 24. The value saturates at `usize::MAX` when it does not fit. A sample count that is not valid is rejected by the transform functions, not by this one.

**It fails when:** It never fails.

**Method:** The scratch holds the input and output of one Fourier transform of length `2*(n-1)` for `Dct1`, `2*(n+1)` for `Dst1` and `2*n` for the other types, plus [fft_scratch_len](#fft_scratch_len) of that length.

**More detail:** The real transforms run through one complex Fourier transform. That transform needs an input buffer, an output buffer and its own scratch. This function adds the three sizes.

**How it fits:** Call it before [real_transform](#real_transform), [inverse_real_transform](#inverse_real_transform) or [real_transform_u](#real_transform_u). It uses [fft_scratch_len](#fft_scratch_len).

**Sources:** method in docs/methods/cosine.md#real_scratch_len.

### real_transform

**In plain words:** Computes a cosine or sine transform of real samples. The result is real.

**Inputs:** `x`: real samples, at least 1 (at least 2 for `Dct1`), all finite, with a Fourier length that fits in 32 bits. `kind`: one of `Dct1` to `Dct4`, `Dst1` to `Dst4`. `norm`: `Backward`, `Ortho` or `Forward`. `out`: a slice with the length of `x`. `scratch`: at least [real_scratch_len](#real_scratch_len)`(n, kind)` complex items.

**Result:** The kernel is `2*cos(pi*(j+a)*(k+b)/d)` or `2*sin(...)`. The offsets `(a, b)` are `(0, 0)`, `(1/2, 0)`, `(0, 1/2)`, `(1/2, 1/2)` for cosine types I to IV, and `(1, 1)`, `(1/2, 1)`, `(1, 1/2)`, `(1/2, 1/2)` for sine types I to IV. `d` is `n-1` for `Dct1`, `n+1` for `Dst1` and `n` otherwise. `Backward` has no scale, `Forward` divides by `2*d`, and `Ortho` divides by `sqrt(2*d)` with the endpoint factors that make the matrix orthogonal. For `[1, 2]` with `Dct2` and `Backward`, `out[0]` is 6.

**It fails when:** `x` is empty, `Dct1` has fewer than 2 samples, a value of `x` is not finite, or the Fourier length is above 2^32 - 1 (all name `x`); `out` has another length than `x`; `scratch` is shorter than [real_scratch_len](#real_scratch_len). Or size arithmetic overflows (`Overflow`). `out` is unchanged on input errors.

**Method:** One complex Fourier transform with a phase rotation, in `O(n log n)` work.

**More detail:** A cosine transform writes the samples as a sum of cosine waves of different frequencies, and a sine transform does the same with sine waves. The eight types differ in how the wave meets the ends of the list. The conventions are those of `scipy.fft`. Type II is the one that is often called "the" DCT. The `Ortho` norm makes the transform matrix [orthogonal](https://en.wikipedia.org/wiki/Orthogonal_matrix). The methods are the [discrete cosine transform](https://en.wikipedia.org/wiki/Discrete_cosine_transform) and the [discrete sine transform](https://en.wikipedia.org/wiki/Discrete_sine_transform).

**How it fits:** [inverse_real_transform](#inverse_real_transform) undoes it. [real_transform_u](#real_transform_u) adds uncertainties. [transform_axes](#transform_axes) applies it to one axis of an array. It runs one [fft](#fft) inside.

**In Go:** `RealTransform with types V to VIII`; see `docs/go.md`.

**In Perl:** `real_transform` with `kind` 4 to 7 (types V to VIII); see `docs/perl.md`.

**In MATLAB:** `ricemath.spectralcore.real_transform` and the related names; see `docs/matlab.md`.

**In Excel (Office add-in):** `SPECTRALCORE.REAL_TRANSFORM`, `SPECTRALCORE.INVERSE_REAL_TRANSFORM` and `SPECTRALCORE.REAL_TRANSFORM_U` with `kind` 4 to 7; see `docs/excel.md`.

**In Excel (XLL):** `SPECTRALCORE.REAL_TRANSFORM`, `SPECTRALCORE.INVERSE_REAL_TRANSFORM` and `SPECTRALCORE.REAL_TRANSFORM_U` with `kind` 4 to 7; see `docs/excel-xll.md`.

**In R:** `real_transform`, `inverse_real_transform` and `real_transform_u` with `kind` 4 to 7; see `r/README.md`.

**Sources:** method in docs/methods/cosine.md#real_transform; makhoul1980 (not read, algorithm); scipy-fft (not read, see-also); in the gap list: only the scipy documentation and makhoul1980, not read; no derivation.

### inverse_real_transform

**In plain words:** Undoes [real_transform](#real_transform): it gives back the samples from the coefficients. Use the same `kind` and `norm` as for the forward call.

**Inputs:** The same as [real_transform](#real_transform): `x` holds the coefficients.

**Result:** The samples. For `[3, -1]` with `Dct1` and `Backward` the result is `[1, 2]`.

**It fails when:** The same as [real_transform](#real_transform). `out` is unchanged on input errors.

**Method:** The matching transform with the scale exchanged.

**More detail:** Types II and III are the inverse of each other. Types I and IV are their own inverse. `Backward` and `Forward` exchange their scale; `Ortho` keeps its scale and its endpoint weights.

**How it fits:** [real_transform](#real_transform) is the forward function. [real_scratch_len](#real_scratch_len) gives the scratch size.

**Sources:** same as `real_transform`; in the gap list: same-as real_transform, which is not complete.

### real_transform_u

**In plain words:** Does the work of [real_transform](#real_transform) and also gives the standard uncertainty of each coefficient. Use it when the samples have errors.

**Inputs:** `x`, `kind`, `norm`, `out` and `scratch` as for [real_transform](#real_transform). `std_dev`: one real value for each sample, or one for all, finite and not negative. `std_out`: a slice with the length of `x`.

**Result:** `out` has the same bits as [real_transform](#real_transform). `std_out[k]` is the exact standard uncertainty of `out[k]`. Zero uncertainties give zero. For `[1, 2]` with `std_dev = [0]` and `Dct2` and `Ortho`, `std_out` is `[0, 0]`.

**It fails when:** [real_transform](#real_transform) fails, `std_dev` has an invalid value or length, or `std_out` has another length than `x`. The outputs are unchanged on input errors.

**Method:** A Fourier transform of the weighted variances at twice the frequency.

**More detail:** The transform is linear with a matrix `A`, so `std_out[k]` is the square root of the sum over `j` of `(A[k,j] × std_dev[j])^2`. The squares of a cosine and a sine are `(1 + cos(2t)) / 2` and `(1 - cos(2t)) / 2`. So the sum becomes a Fourier transform at twice the frequency, and costs `O(n log n)`. The errors of two samples are independent. The rule is the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** [real_transform](#real_transform) gives the same values without uncertainties. [transform_axes_u](#transform_axes_u) does the same on chosen axes of an array.

**Sources:** same as `real_transform`; in the gap list: same-as real_transform, which is not complete.

## More transform types

The transforms below work from their defining sums. The cost is `O(n^2)` (for `walsh_hadamard`, `O(n log n)`). They need no scratch slice.

### Types V to VIII

[real_transform](#real_transform), [inverse_real_transform](#inverse_real_transform) and [real_transform_u](#real_transform_u) also take `kind` values `Dct5` to `Dct8` and `Dst5` to `Dst8`. They work from the defining sum, so the cost is `O(n^2)` and they need no scratch: [real_scratch_len](#real_scratch_len) gives 0 for them.

**Definition:** `out[k]` is the sum over `j` of `x[j]` times `cos(2*pi*(j+a)*(k+b)/M)` (or `sin`). The offsets `(a, b)` are `(0, 0)`, `(1/2, 0)`, `(0, 1/2)`, `(1/2, 1/2)` for types V to VIII. The sine types use `j+1` where `a` is 0 and `k+1` where `b` is 0. `M` is `2n-1` for `Dct5`, `Dct6`, `Dct7` and `Dst8`, and `2n+1` for `Dct8`, `Dst5`, `Dst6` and `Dst7`.

**Normalization:** `Backward` has no scale. `Forward` scales by `4/M` and `Ortho` by `2/sqrt(M)`.

**Inverse:** [inverse_real_transform](#inverse_real_transform) undoes it with the same `kind` and `norm`. Types V and VIII are their own inverse and types VI and VII are the inverse of each other, each with the scale `4/M` between the two directions and a weight of one half on the first or last value of one side.

**Uncertainty:** `real_transform_u` gives `std_out[k]` as the square root of the sum over `j` of `(A[k,j] * std_dev[j])^2`, where `A` is the matrix of the transform.

**It fails when:** `x` is empty or has a value that is not finite (both name `x`), or `out` has another length than `x`.

### hartley

**In plain words:** Computes the discrete Hartley transform. It is like the Fourier transform but real.

**Inputs:** `x`: real samples, at least 1, all finite. `norm`. `out`: a slice with the length of `x`.

**Result:** `out[k]` is the sum over `j` of `x[j] * (cos(2*pi*j*k/n) + sin(2*pi*j*k/n))`. `Backward` does not scale, `Forward` scales by `1/n` and `Ortho` by `1/sqrt(n)`. With `Ortho` the sum of squares does not change. For `[1, 2]` the result is `[3, -1]`.

**It fails when:** `x` is empty or not finite, or `out` has another length than `x`.

**How it fits:** [inverse_hartley](#inverse_hartley) undoes it: it is the same sum with the scale of the other direction. [hartley_u](#hartley_u) adds uncertainties (inputs `std_dev`, `std_out` as for [trig_transform_u](#trig_transform_u)).

**In C#:** `Hartley`, `InverseHartley` (64-bit and 32-bit) and `HartleyU` (64-bit only). Input real, output real of the same length. See `csharp/README.md`.

**In Go:** `Hartley, InverseHartley, HartleyU`; see `docs/go.md`.

**In Perl:** `hartley`, `inverse_hartley`, `hartley_u`; see `docs/perl.md`.

**In MATLAB:** `ricemath.spectralcore.hartley` and the related names; see `docs/matlab.md`.

**In Excel (Office add-in):** `HARTLEY`, `INVERSE_HARTLEY`, `HARTLEY_U`; see `docs/excel.md`.

**In Excel (XLL):** `HARTLEY`, `INVERSE_HARTLEY`, `HARTLEY_U`; see `docs/excel-xll.md`.

**In R:** `hartley`, `inverse_hartley`, `hartley_u`; see `r/README.md`.

**In Ada:** `T.Hartley`, `T.Inverse_Hartley` and `T.Hartley_U` of `Generic_Trig`; see `docs/ada.md`.

**Sources:** method in docs/methods/trig.md#hartley.

### mdct

**In plain words:** Computes the modified discrete cosine transform of a block of `2N` samples. It gives `N` coefficients.

**Inputs:** `x`: `2N` finite samples, with `N` at least 1. `window`: `2N` finite values chosen by the caller. `out`: a slice of length `N`.

**Result:** `out[k]` is the sum over `n` of `window[n] * x[n] * cos(pi/N * (n + 1/2 + N/2) * (k + 1/2))`.

**It fails when:** `x` has zero or an odd length, `window` has another length than `x`, `out` does not have length `N`, or a value is not finite.

**How it fits:** [imdct](#imdct) gives a block of `2N` samples from `N` coefficients: `y[n] = 2/N * window[n] * sum_k X[k] * cos(...)`. Add the blocks with an overlap of `N` samples. If the window obeys `w[n]^2 + w[n+N]^2 = 1` (Princen-Bradley, for example a sine window), the sum gives back the signal in the parts where two blocks meet.

**In C#:** `Mdct(x, window)`: `2N` real samples in, `N` coefficients out. `Imdct(x, window)` gives `2N` samples back. A window of the wrong length throws `SpectralCoreException`. See `csharp/README.md`.

**In Go:** `Mdct` and `Imdct`; see `docs/go.md`.

**In Perl:** `mdct`, `imdct`; see `docs/perl.md`.

**In MATLAB:** `ricemath.spectralcore.mdct` and the related names; see `docs/matlab.md`.

**In Excel (Office add-in):** `MDCT`, `IMDCT`; see `docs/excel.md`.

**In Excel (XLL):** `MDCT`, `IMDCT`; see `docs/excel-xll.md`.

**In R:** `mdct`, `imdct`; see `r/README.md`.

**In Ada:** `T.Mdct` and `T.Imdct` of `Generic_Trig`; see `docs/ada.md`.

**Sources:** method in docs/methods/trig.md#mdct.

### walsh_hadamard

**In plain words:** Computes the Walsh-Hadamard transform: sums and differences of the samples, with only plus and minus signs.

**Inputs:** `x`: finite samples, with a length that is a power of two. `order`: `Natural` or `Sequency` (rows sorted by the number of sign changes). `norm`: `Backward` (no scale), `Forward` (`1/n`) or `Ortho` (`1/sqrt(n)`). `out`: a slice with the length of `x`.

**Result:** In natural order `out[k]` is the sum over `j` of `(-1)^popcount(j AND k) * x[j]`. For `[1, 2, 3, 4]` the natural result is `[10, -2, -4, 0]` and the sequency result is `[10, -4, 0, -2]`.

**It fails when:** `x` is empty, not finite, or its length is not a power of two (all name `x`), or `out` has another length than `x`.

**How it fits:** [inverse_walsh_hadamard](#inverse_walsh_hadamard) undoes it for the same `order` and `norm`.

**In Ada:** `T.Walsh_Hadamard` and `T.Inverse_Walsh_Hadamard` of `Generic_Trig`; see `docs/ada.md`.

**Sources:** method in docs/methods/trig.md#walsh_hadamard.

## Arrays, frequencies and shifts

**In C#:** `WalshHadamard(x, order, norm)` and `InverseWalshHadamard`. The length must be a power of 2, else `SpectralCoreException` (kind `Length`). Example: `WalshHadamard([1, 2, 3, 4])` gives `[10, -2, -4, 0]`. See `csharp/README.md`.

**In Go:** `WalshHadamard` and `InverseWalshHadamard`; see `docs/go.md`.

**In Perl:** `walsh_hadamard`, `inverse_walsh_hadamard`; see `docs/perl.md`.

**In MATLAB:** `ricemath.spectralcore.walsh_hadamard` and the related names; see `docs/matlab.md`.

**In Excel (Office add-in):** `WALSH_HADAMARD`, `INVERSE_WALSH_HADAMARD`; see `docs/excel.md`.

**In Excel (XLL):** `WALSH_HADAMARD`, `INVERSE_WALSH_HADAMARD`; see `docs/excel-xll.md`.

**In R:** `walsh_hadamard`, `inverse_walsh_hadamard`; see `r/README.md`.

**In Fortran:** `rfftn`, `irfftn`, `hartley`, `inverse_hartley`, `mdct`, `imdct`, `walsh_hadamard`, `inverse_walsh_hadamard`, and `RM_DCT5` to `RM_DST8` for `real_transform`; see `fortran/README.md`.

**In COBOL:** the paragraphs `rm-rfftn`, `rm-irfftn`, `rm-hartley`, `rm-mdct`, `rm-walsh-hadamard` and their `-u`, `-f32` and inverse forms, and `rm-dct5` to `rm-dst8`; see `cobol/README.md`.

**In Java:** `rfftn`, `irfftn`, `hartley`, `inverseHartley`, `mdct`, `imdct`, `walshHadamard`, `inverseWalshHadamard` and the `U` forms, and `Kind.DCT5` to `Kind.DST8`; see `java/README.md`.

**In Ada:** `Hartley`, `Inverse_Hartley`, `Hartley_U`, `Mdct`, `Imdct`, `Walsh_Hadamard` and `Inverse_Walsh_Hadamard` of `Generic_Trig`, and `Rfftn` and `Irfftn` of `Generic_Axes`; see `docs/ada.md`.

### fftn_scratch_len

**In plain words:** Tells how long the `scratch` slice must be for [fftn](#fftn) and [fftn_u](#fftn_u).

**Inputs:** `shape`: the length of each axis. `axes`: the axes that you transform.

**Result:** Two lines and the scratch of one line, for the longest of the `axes`. An axis that is not in `shape` counts as 0. For `shape = [3, 4]` and `axes = [0, 1]` the result is `8 + fft_scratch_len(4)`. It saturates at `usize::MAX` when it does not fit.

**It fails when:** It never fails.

**Method:** A count from the longest axis.

**More detail:** The function works on one line at a time. A line is all the items along one axis with the other indices fixed. So the scratch needs room only for the longest line, not for the whole array.

**How it fits:** Call it before [fftn](#fftn) or [fftn_u](#fftn_u). It is built from [fft_scratch_len](#fft_scratch_len).

**Sources:** method in docs/methods/axes.md#fftn_scratch_len.

### fftn

**In plain words:** Finds the frequencies along the axes that you choose of an array with several axes, such as an image or a data cube.

**Inputs:** `x`: the items in C order. `shape`: the length of each axis, each from 1 to 2^32 - 1. `axes`: the axes to transform, in any order, no axis two times. `direction`, `norm`: as for [fft](#fft). `out`: a slice with the items of the shape. `scratch`: at least [fftn_scratch_len](#fftn_scratch_len)`(shape, axes)` items.

**Result:** An array of the same shape. With no axes the result is a copy of `x`. For a `2 × 2` array `[1, 2, 3, 4]`, both axes, `Forward` and `Backward`, `out[0]` is 10 and `out[3]` is 0.

**It fails when:** a length of `shape` is 0 or above 2^32 - 1, or an axis is two times in `axes` or not in the shape (`InvalidInput`). The shape has too many items (`Overflow`); `x` or `out` does not have the items of the shape, or `scratch` is too short (`Length`). A value of `x` is not finite. These errors leave `out` unchanged. A value that grows beyond the float range during the work gives an error that names `x`; `out` then holds part of the work.

**Method:** The one-axis [fft](#fft) on each line along each axis.

**More detail:** A multidimensional transform is a one-axis transform along each axis in turn. Each axis is scaled by `norm` with its own length, so the whole factor is the one of NumPy `fftn` with the same `norm`. The array is a slice in C order: the last index changes fastest. The method is the [multidimensional transform](https://en.wikipedia.org/wiki/Multidimensional_transform).

**How it fits:** [transform_axes](#transform_axes) lets each axis have a different transform. [fftshift](#fftshift) moves the zero frequency to the middle for a plot. [fftn_u](#fftn_u) adds uncertainties.

**Sources:** method in docs/methods/axes.md#fftn; numpy-fft (not read, see-also); in the gap list: only the numpy documentation, not read.

### fftn_u

**In plain words:** Does the work of [fftn](#fftn) and also gives the variance of each result. Use it when the array has measurement errors.

**Inputs:** `x`, `shape`, `axes`, `out` and `scratch` as for [fftn](#fftn). `std_dev`: one `Complex` for each sample, or one for all. `(direction, norm)`: given as one pair. `variance`: a slice of `ComplexVariance` with the items of the shape.

**Result:** `out` has the same bits as the result of [fftn](#fftn). `variance` is exact. For a `2 × 2` array of `1, 2, 3, 4` with `std_dev` of 1 and both axes, `variance[0].re` is 4.

**It fails when:** [fftn](#fftn) fails, or `std_dev` or `variance` has a wrong length or a value that is negative or not finite. The outputs are then unchanged.

**Method:** One more transform of the differences of the two variances of each sample over all axes, read at twice each frequency.

**More detail:** The variance cannot come from the one-axis rule applied axis by axis, because the errors of the outputs of the first axis are not independent. So the function takes the sum of the variances and their difference over all axes at once. The errors of two samples are independent. The result is exact, as in [fft_u](#fft_u).

**How it fits:** [fft_u](#fft_u) is the case of one axis. [transform_axes_u](#transform_axes_u) allows a different transform on each axis.

**Sources:** same as `fftn`; in the gap list: same-as fftn, which is not complete.

### rfftn_scratch_len

**In plain words:** Tells how long the `scratch` slice must be for [rfftn](#rfftn) and [rfftn_u](#rfftn_u).

**Inputs:** `shape`: the length of each axis. `axes`: the axes that you transform.

**Result:** The same number as [fftn_scratch_len](#fftn_scratch_len). For `shape = [3, 4]` and `axes = [0, 1]` it is `8 + fft_scratch_len(4)`.

**It fails when:** It never fails.

**Method:** A count from the longest axis.

**How it fits:** Call it before [rfftn](#rfftn) or [rfftn_u](#rfftn_u).

**Sources:** method in docs/methods/realn.md#rfftn_scratch_len.

### irfftn_scratch_len

**In plain words:** Tells how long the `scratch` slice must be for [irfftn](#irfftn) and [irfftn_u](#irfftn_u).

**Inputs:** `shape`: the length of each axis of the real array. `axes`: the axes that you transform.

**Result:** The items of the half spectrum, plus [rfftn_scratch_len](#rfftn_scratch_len). For `shape = [3, 4]` and `axes = [0, 1]` it is `9 + fftn_scratch_len([3, 4], [0, 1])`. It saturates at `usize::MAX`.

**It fails when:** It never fails.

**Method:** A count of one copy of the half spectrum and of the longest line.

**How it fits:** Call it before [irfftn](#irfftn) or [irfftn_u](#irfftn_u). A slice of this length also serves [rfftn](#rfftn).

**Sources:** method in docs/methods/realn.md#irfftn_scratch_len.

### rfftn

**In plain words:** Finds the frequencies along the axes that you choose of a real array, such as an image or a volume. It gives only the half of the spectrum that is not redundant, so it needs about half the memory of [fftn](#fftn).

**Inputs:** `x`: the real items in C order. `shape`: the length of each axis, each from 1 to 2^32 - 1. `axes`: the axes to transform, at least one, no axis two times. The last axis in `axes` is the real axis. `norm`: as for [fft](#fft). `out`: a slice of `Complex` with the items of the half spectrum. `scratch`: at least [rfftn_scratch_len](#rfftn_scratch_len)`(shape, axes)` items.

**Result:** The array has the shape of `x`, except that the real axis of length `n` has `n / 2 + 1` bins. The values are those of [fftn](#fftn) on the same data. For a `2 × 2` array `[1, 2, 3, 4]` and both axes, `out[0]` is 10 and `out[1]` is -2.

**It fails when:** a length of `shape` is 0 or above 2^32 - 1, `axes` is empty, an axis is two times in `axes` or not in the shape, or a value of `x` is not finite (`InvalidInput`). The shape has too many items (`Overflow`); `x` or `out` does not have its items, or `scratch` is too short (`Length`). These errors leave `out` unchanged.

**Method:** The one-axis [fft](#fft) on each line of the real axis, then along each other axis.

**More detail:** The spectrum of real data is mirrored: the bin at `-k` is the conjugate of the bin at `k`. So the bins after `n / 2` on the real axis carry no new information.

**How it fits:** [irfftn](#irfftn) goes back. [rfft](#rfft) is the case of one axis. [rfftn_u](#rfftn_u) adds uncertainties.

**In C#:** `Rfftn(x, shape, axes, norm)`: real input, the complex half spectrum out as re, im pairs. The last axis has `n / 2 + 1` bins. See `csharp/README.md`.

**In Go:** `Rfftn, RfftnU`; see `docs/go.md`.

**In Perl:** `rfftn`, `rfftn_u`; see `docs/perl.md`.

**In MATLAB:** MATLAB has no call for it: the output size depends on the shape, so the MEX gateway cannot give a fixed size; see `docs/matlab.md`.

**In Excel (Office add-in):** `RFFTN`, `RFFTN_U`; see `docs/excel.md`.

**In Excel (XLL):** `RFFTN`, `RFFTN_U`; see `docs/excel-xll.md`.

**In R:** `rfftn`, `rfftn_u`; see `r/README.md`.

**Sources:** method in docs/methods/realn.md#rfftn; numpy-fft (not read, see-also); in the gap list: only the numpy documentation, not read.

### rfftn_u

**In plain words:** Does the work of [rfftn](#rfftn) and also gives the variance of each result. Use it when the real array has measurement errors.

**Inputs:** `x`, `shape`, `axes`, `norm`, `out` and `scratch` as for [rfftn](#rfftn). `std_dev`: one real value for each sample, or one for all. `variance`: a slice of `ComplexVariance` with the items of the half spectrum.

**Result:** `out` has the same bits as the result of [rfftn](#rfftn). `variance` is exact. With `std_dev` of 0 it is 0 everywhere. For a `2 × 2` array `[1, 2, 3, 4]` with `std_dev` of 0.5, `variance[0].re` is 1.

**It fails when:** [rfftn](#rfftn) fails, or `std_dev` or `variance` has a wrong length or a value that is negative or not finite. The outputs are then unchanged.

**Method:** The sums of the squared uncertainties, taken directly with the kernel at once and at twice each frequency.

**More detail:** The errors of two samples are independent. The work is the number of bins times the number of samples, so use it for arrays of moderate size.

**How it fits:** [rfftn](#rfftn) gives the same values without variances. [fftn_u](#fftn_u) is the form for complex data.

**In C#:** `RfftnU` (64-bit only). See `csharp/README.md`.

**Sources:** same as `rfftn`; in the gap list: same-as rfftn, which is not complete.

### irfftn

**In plain words:** Goes back from the half spectrum of [rfftn](#rfftn) to the real array.

**Inputs:** `x`: the half spectrum in C order. `shape`: the length of each axis of the real result, so the real length is given, not guessed. `axes`, `norm` as for [rfftn](#rfftn). `out`: a real slice with the items of `shape`. `scratch`: at least [irfftn_scratch_len](#irfftn_scratch_len)`(shape, axes)` items.

**Result:** The real array. With the same `norm` it undoes [rfftn](#rfftn) for odd and for even lengths. For the bins of [rfftn](#rfftn) of `[1, 2, 3, 4]` on a `2 × 2` array it gives `[1, 2, 3, 4]`.

**It fails when:** the same cases as [rfftn](#rfftn), with `x` of the length of the half spectrum and `out` of the length of `shape`. The imaginary part of the bins 0 and `n / 2` of the real axis is not used. `out` is unchanged on an error.

**Method:** The inverse [fft](#fft) along each other axis, then the inverse on each line of the real axis.

**How it fits:** [rfftn](#rfftn) is the forward function. [irfft](#irfft) is the case of one axis. [irfftn_u](#irfftn_u) adds uncertainties.

**In C#:** `Irfftn(x, shape, axes, norm)`: `shape` is the shape of the real result. See `csharp/README.md`.

**In Go:** `Irfftn, IrfftnU`; see `docs/go.md`.

**In Perl:** `irfftn`, `irfftn_u`; see `docs/perl.md`.

**In MATLAB:** MATLAB has no call for it: the output size depends on the shape, so the MEX gateway cannot give a fixed size; see `docs/matlab.md`.

**In Excel (Office add-in):** `IRFFTN`, `IRFFTN_U`; see `docs/excel.md`.

**In Excel (XLL):** `IRFFTN`, `IRFFTN_U`; see `docs/excel-xll.md`.

**In R:** `irfftn`, `irfftn_u`; see `r/README.md`.

**Sources:** method in docs/methods/realn.md#irfftn; numpy-fft (not read, see-also); in the gap list: only the numpy documentation, not read.

### irfftn_u

**In plain words:** Does the work of [irfftn](#irfftn) and also gives the standard uncertainty of each sample. Use it when the bins have errors.

**Inputs:** `x`, `shape`, `axes`, `norm`, `out` and `scratch` as for [irfftn](#irfftn). `std_dev`: one `Complex` for each bin of the half spectrum, or one for all. `out_std_dev`: a real slice with the items of `shape`.

**Result:** `out` has the same bits as the result of [irfftn](#irfftn). `out_std_dev` is exact. With `std_dev` of 0 it is 0 everywhere.

**It fails when:** [irfftn](#irfftn) fails, or `std_dev` or `out_std_dev` has a wrong length or a value that is negative or not finite. The outputs are then unchanged.

**Method:** The sums of the squared uncertainties of the bins, each times the squared kernel, with weight 2 for a bin that stands for itself and its mirror.

**How it fits:** [irfftn](#irfftn) gives the same samples without uncertainties. [rfftn_u](#rfftn_u) is the forward function.

**In C#:** `IrfftnU` (64-bit only). See `csharp/README.md`.

**Sources:** same as `irfftn`; in the gap list: same-as irfftn, which is not complete.

### fftfreq

**In plain words:** Lists the frequency of each bin of [fft](#fft), so that you can label a spectrum.

**Inputs:** `spacing`: the distance between two samples, in the unit of your choice; it is not 0 and finite. `out`: a slice of `N` items, from 1 to 2^32 - 1.

**Result:** `out` holds `0, 1, ..., (n - 1) / 2, -(n / 2), ..., -1`, each divided by `n × spacing`: cycles for each unit of spacing, in the order of NumPy `fftfreq`. For `spacing = 1` and 5 items it is `[0, 0.2, 0.4, -0.4, -0.2]`.

**It fails when:** `out` is empty or has more than 2^32 - 1 items (`Length` naming `out`), or `spacing` is 0 or not finite (`InvalidInput` naming `spacing`). `out` is then unchanged.

**Method:** The list of the bin numbers, divided by `n × spacing`.

**More detail:** The second half of the list has negative frequencies. A negative frequency is a wave that turns the other way round. For a real signal, each negative bin is the mirror of a positive one. If the spacing is a time in seconds, the unit is hertz. With 5 samples, bin 1 means one cycle in five samples.

**How it fits:** [rfftfreq](#rfftfreq) is the list for [rfft](#rfft). [fftshift](#fftshift) sorts the list, and the spectrum, from the lowest to the highest frequency.

**Sources:** method in docs/methods/axes.md#fftfreq; numpy-fft (not read, see-also).

### rfftfreq

**In plain words:** Lists the frequency of each bin of [rfft](#rfft), so that you can label a spectrum.

**Inputs:** `n`: the number of samples, from 1 to 2^32 - 1. `spacing`: as for [fftfreq](#fftfreq). `out`: a slice of `n / 2 + 1` items.

**Result:** `0, 1, ..., n / 2`, each divided by `n × spacing`. For `n = 4` and `spacing = 0.5` it is `[0, 0.5, 1]`.

**It fails when:** `n` is 0 or above 2^32 - 1, or `out` does not have `n / 2 + 1` items (`Length`); `spacing` is 0 or not finite (`InvalidInput`). `out` is then unchanged.

**Method:** The list of the bin numbers, divided by `n × spacing`.

**More detail:** The length of `out` alone does not give `n`, because two values of `n` give the same number of bins. So `n` is an argument. All frequencies are zero or positive.

**How it fits:** Use it with [rfft](#rfft) and [irfft](#irfft). [fftfreq](#fftfreq) is the list for [fft](#fft), which also has negative frequencies.

**Sources:** method in docs/methods/axes.md#rfftfreq; numpy-fft (not read, see-also).

### fftshift

**In plain words:** Moves the zero frequency to the middle of the chosen axes, in place. Use it to draw a spectrum with the lowest frequency in the centre.

**Inputs:** `x`: the items in C order (any type). `shape`: the length of each axis. `axes`: the axes to shift.

**Result:** `x` changed in place. For `[0, 1, 2, 3, -4, -3, -2, -1]`, one axis of length 8, the result is `[-4, -3, -2, -1, 0, 1, 2, 3]`.

**It fails when:** The shape or axes are wrong, as for [fftn](#fftn), or `x` does not have the items of the shape (`Length` naming `x`). `x` is then unchanged.

**Method:** A roll of each line to the right by `n / 2` places, done with three reversals.

**More detail:** The roll moves each line `n / 2` places to the right (rounded down). For 5 items the order `[0, 1, 2, -2, -1]` becomes `[-2, -1, 0, 1, 2]`, so the zero frequency lands at index 2. The function is the same as NumPy `fftshift`.

**How it fits:** Apply it to the output of [fft](#fft) or [fftn](#fftn), and to the list of [fftfreq](#fftfreq), to keep the two in the same order. [ifftshift](#ifftshift) undoes it.

**Sources:** method in docs/methods/axes.md#fftshift; numpy-fft (not read, see-also).

### ifftshift

**In plain words:** Undoes [fftshift](#fftshift): it moves the zero frequency back to the first item of each chosen axis, in place.

**Inputs:** The same as [fftshift](#fftshift).

**Result:** `x` changed in place. For `[-2, -1, 0, 1, 2]` the result is `[0, 1, 2, -2, -1]`.

**It fails when:** The same as [fftshift](#fftshift).

**Method:** A roll of each line to the right by `n - n / 2` places, which is the other direction.

**More detail:** Use it when a spectrum is in the centred order and you want the order that [fft](#fft) uses, for example before an inverse transform. For an even length, [fftshift](#fftshift) and `ifftshift` give the same result. For an odd length they differ by one place.

**How it fits:** It is the inverse of [fftshift](#fftshift). Use it before [fft](#fft) or [fftn](#fftn) on a centred spectrum.

**Sources:** method in docs/methods/axes.md#ifftshift; numpy-fft (not read, see-also).

## Mixed axes and batches

### transform_axes_scratch_len

**In plain words:** Tells how long the `scratch` slice must be for [transform_axes](#transform_axes) and [transform_axes_u](#transform_axes_u).

**Inputs:** `shape`: the length of each axis. `kinds`: the `AxisKind` of each axis.

**Result:** Four lines and the work of one line, for the axis that needs the most. An axis with `None` needs nothing. A `kinds` list of the wrong length counts the axes that it has. The value saturates at `usize::MAX`. For `shape = [3, 4]` with `[None, Fourier(Forward)]` the result is at least 16.

**It fails when:** It never fails.

**Method:** A count from the longest line that a transform acts on.

**More detail:** A line goes through a real or a Fourier transform one at a time, so the scratch needs room for the longest of them.

**How it fits:** Call it before [transform_axes](#transform_axes) or [transform_axes_u](#transform_axes_u). It uses [fft_scratch_len](#fft_scratch_len) and [real_scratch_len](#real_scratch_len).

**Sources:** method in docs/methods/mixed.md#transform_axes_scratch_len.

### transform_axes

**In plain words:** Applies a different transform on each axis of an array: a Fourier transform on one axis, a cosine transform on another, none on a third.

**Inputs:** `x`: complex items in C order. `shape`: the length of each axis. `kinds`: one `AxisKind` for each axis. `norm`: `Backward`, `Ortho` or `Forward`. `out`: a slice with the items of the shape. `scratch`: at least [transform_axes_scratch_len](#transform_axes_scratch_len)`(shape, kinds)` items.

**Types V to VIII:** `transform_axes` and `transform_axes_u` return an `InvalidInput` error for `Real` kinds of types V to VIII (`Dct5` to `Dst8`).

**Result:** An array of the same shape. For a `2 × 2` array `[1, 2, 3, 4]` with `[Fourier(Forward), Real(Dct2)]` and `Backward`, `out[0]` is 20.

**It fails when:** a length of `shape` is 0 or above 2^32 - 1, a Fourier length is too long, or a value of `x` is not finite (`InvalidInput`); `kinds` has another length than `shape`, `Dct1` has fewer than two samples, `x` or `out` does not have the items of the shape, or `scratch` is short (`Length`). The shape has too many items (`Overflow`). `out` is then unchanged.

**Method:** The axes go in index order. A Fourier axis uses [fft](#fft), a real axis uses [real_transform](#real_transform) on the real and on the imaginary part one by one, and `None` leaves the axis as it is.

**More detail:** Some data needs a Fourier transform along one direction and a cosine transform along another. For example, a jet image with the shape `[phi, eta]` and the kinds `[Fourier(Forward), Real(Dct2)]`: the angle phi is periodic, and eta is not. The work is the sum over the axes of the number of items times `log n` of the axis length.

**How it fits:** With the same Fourier transform on every axis it matches [fftn](#fftn). `AxisKind` names the choices. [transform_axes_u](#transform_axes_u) adds uncertainties.

**Sources:** method in docs/methods/mixed.md#transform_axes; in the gap list: no source named; the method section is not a full derivation.

### transform_axes_u

**In plain words:** Does the work of [transform_axes](#transform_axes) and also gives the variance of each result. Use it when the array has measurement errors.

**Inputs:** `x`, `shape`, `kinds`, `norm`, `out` and `scratch` as for [transform_axes](#transform_axes). `std_dev`: one `Complex` for each sample, or one for all. `variance`: a slice of `ComplexVariance` with the items of the shape.

**Result:** `out` has the same bits as the result of [transform_axes](#transform_axes). `variance` is exact. For the `2 × 2` array of `1, 2, 3, 4` with `[Fourier(Forward), None]`, `std_dev` of 1 and `Backward`, `variance[0].re` is 2.

**It fails when:** [transform_axes](#transform_axes) fails, `std_dev` has a wrong length or a value that is negative or not finite, or `variance` has a wrong length. The outputs are then unchanged.

**Method:** The sum `S` of the variances of the two parts and their difference `D` go through the axes one after the other, `S` through the squared moduli of the kernel and `D` through the squared kernel. Each squared kernel is taken directly from the sum, not by a fast method.

**More detail:** The kernel of the whole transform is the product of the kernels of the axes, so its squares are products too. The cost is, for each axis of length `n`, `n` times the items for a Fourier axis, and `n log n` times the items for a real axis. The errors of two samples are independent. The result is exact.

**How it fits:** [transform_axes](#transform_axes) gives the same values without variances. [fftn_u](#fftn_u) is the case with a Fourier transform on each axis.

**Sources:** same as `transform_axes`; in the gap list: same-as transform_axes, which is not complete.

### fft_batch_scratch_len

**In plain words:** Tells how long the `scratch` slice must be for [fft_batch](#fft_batch) and [fft_batch_u](#fft_batch_u).

**Inputs:** `offsets`: the row boundaries, as for [fft_batch](#fft_batch).

**Result:** The scratch of the longest row. For `offsets = [0, 2, 7]` it equals [fft_scratch_len](#fft_scratch_len)`(5)`. It saturates at `usize::MAX`; a falling list counts the rows that it has.

**It fails when:** It never fails.

**Method:** The maximum of [fft_scratch_len](#fft_scratch_len) over the rows.

**More detail:** The rows go through the transform one after the other, so one scratch slice of the longest row is enough for all of them.

**How it fits:** Call it before [fft_batch](#fft_batch) or [fft_batch_u](#fft_batch_u). It uses [fft_scratch_len](#fft_scratch_len).

**Sources:** method in docs/methods/mixed.md#fft_batch_scratch_len.

### fft_batch

**In plain words:** Transforms many rows of unequal length in one call. Each row gets its own Fourier transform.

**Inputs:** `x`: all the rows, one after the other. `offsets`: row `i` is `x[offsets[i]..offsets[i + 1]]`. The offsets start at 0, do not fall, and end at the length of `x`. `direction`, `norm`: as for [fft](#fft). `out`: a slice with the length of `x`. `scratch`: at least [fft_batch_scratch_len](#fft_batch_scratch_len)`(offsets)` items.

**Result:** `out` holds the transform of each row in the place of that row. An empty row gives an empty row. For `x = [1, 2, 3]` and `offsets = [0, 2, 2, 3]`, the results are `[3, -1]`, an empty row and `[3]`.

**It fails when:** `offsets` break the rules above or a row is longer than 2^32 - 1, or a value of `x` is not finite (`InvalidInput`); `out` has another length than `x`, or `scratch` has fewer than [fft_batch_scratch_len](#fft_batch_scratch_len) items (`Length`). `out` is then unchanged.

**Method:** The [fft](#fft) on each row.

**More detail:** Each row has the bits of [fft](#fft) on that row alone, with its own length for `norm`. This helps with data such as recordings of different durations, where you do not want to pad each one to the same length.

**How it fits:** For rows of equal length in an array, [fftn](#fftn) is the usual choice. [fft_batch_u](#fft_batch_u) adds uncertainties.

**Sources:** method in docs/methods/mixed.md#fft_batch; in the gap list: no source named; the method section is not a full derivation.

### fft_batch_u

**In plain words:** Does the work of [fft_batch](#fft_batch) and also gives the variance of each result. Use it when the samples have measurement errors.

**Inputs:** `x`, `offsets`, `direction`, `norm`, `out` and `scratch` as for [fft_batch](#fft_batch). `std_dev`: one `Complex` for each sample, or one for all. `variance`: a slice of `ComplexVariance` with the length of `x`.

**Result:** `out` has the same bits as [fft_batch](#fft_batch). Each row has the result of [fft_u](#fft_u) on that row alone. For `x = [1, 2]`, `offsets = [0, 2]` and `std_dev` of 1, `variance[0].re` is 2.

**It fails when:** [fft_batch](#fft_batch) fails, `std_dev` has a wrong length or a value that is negative or not finite, or `variance` has a wrong length.

**Method:** The [fft_u](#fft_u) on each row.

**More detail:** The errors of two samples are independent, also across two rows. So each row has its own variances, and the rows do not mix.

**How it fits:** [fft_batch](#fft_batch) gives the same values without variances. [fft_u](#fft_u) is the case of one row.

**Sources:** same as `fft_batch`; in the gap list: same-as fft_batch, which is not complete.

## Language coverage

Each language folder has each function of the C header. `tools/check_language_functions.py` checks this, and the gate runs it. The exceptions are in [language-coverage.md](../language-coverage.md):

- R, the Excel add-in and the Excel XLL have no 32-bit number type, so they have no `*_f32` function.
- Python and WebAssembly take the standard uncertainties as the option `std_dev` of the plain function: this is their form of each `_u` function.
- Ada has no `rfftn_u` and no `irfftn_u` yet (with their `_f32` forms). The check reports them.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
