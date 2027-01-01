# ricemath-spectral-core

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-core/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-core/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-core/bl <<cut 1363 chars by kit>>

## In plain words

This library finds the frequencies that are hidden in a list of numbers, for example the tones in a recording or the repeat pattern in a measurement. It does this for lists of any length, and it can also tell you how sure you can be of each <<cut 8 chars by kit>>

**What you can do with it:**

- Find the frequencies in a list of complex samples: [fft](#fft). Use [rfft](#rfft) when the samples are real numbers, and [irfft](#irfft) to go back.
- Find the frequencies in an image or another array with several axes: [fftn](#fftn), or a different transform on each axis with [transform_axes](#transform_axes).
- Transform many rows of unequal length in one call: [fft_batch](#fft_batch).
- Compute a cosine or sine transform of types I to IV: [real_transform](#real_transform) and [inverse_real_transform](#inverse_real_transform).
- Get an uncertainty for each result, from the uncertainty of each sample: the `_u` forms, such as [fft_u](#fft_u) and [real_transform_u](#real_transform_u). The guide [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md) e <<cut 13 chars by kit>>
- Turn a result and its uncertainty into an amplitude and a phase: [polar](#polar).
- Label and arrange a spectrum: [fftfreq](#fftfreq), [rfftfreq](#rfftfreq), [fftshift](#fftshift) and [ifftshift](#ifftshift).
- Find a good length for a fast transform: [next_fast_len](#next_fast_len).

**Who uses it:**

- Audio and vibration engineers find the tones in a signal with [fft](#fft) or [rfft](#rfft).
- Physicists and chemists put error bars on a measured spectrum with the `_u` functions, such as [fft_u](#fft_u).
- Signal and image engineers use the cosine transform ([real_transform](#real_transform)), the basis of many image and audio codecs.
- Analysts of detector images use [transform_axes](#transform_axes). The rustdoc of that function gives a jet image with the axes phi and eta as its example.
- Embedded developers need a transform with no heap memory: the library is <abbr title="Rust code that does not use the standard library; it can run on a small chip with no operating system">no_std</abbr> and allocates nothing.

**Main topics:**

- [Discrete Fourier transform](https://en.wikipedia.org/wiki/Discrete_Fourier_transform): turns `N` samples into `N` numbers, one for each frequency.
- [Fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform): a fast way to find that transform. The library uses [Cooley–Tukey](https://en.wikipedia.org/wiki/Cooley%E2%80%93Tukey_FFT_algorithm) steps for lengths with th <<cut 118 chars by kit>>
- [Discrete cosine transform](https://en.wikipedia.org/wiki/Discrete_cosine_transform) and [discrete sine transform](https://en.wikipedia.org/wiki/Discrete_sine_transform): real transforms of types I to IV, with the conventions of [SciPy](h <<cut 36 chars by kit>>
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
- **Bin**: the slot of one frequency in the result. Bin `k` of `N` samples belongs to the frequency `k / (N × spacing)` for the lower half of the bins; the upper half has negative frequencies. See [fftfreq](#fftfreq).
- **[Spectrum](https://en.wikipedia.org/wiki/Frequency_spectrum)**: all the bins together. It shows how much of each frequency the signal has.
- **[Complex number](https://en.wikipedia.org/wiki/Complex_number)**: a number `re + i im` with a real part and an imaginary part. The type `Complex` holds the two parts.
- **[Amplitude](https://en.wikipedia.org/wiki/Amplitude) and [phase](https://en.wikipedia.org/wiki/Phase_(waves))**: the size and the angle of a complex result. [polar](#polar) gives them.
- **[Standard uncertainty](https://en.wikipedia.org/wiki/Measurement_uncertainty)**: the size of the error of a measured value. `std_dev` holds one for each sample.
- **[Variance](https://en.wikipedia.org/wiki/Variance) and [covariance](https://en.wikipedia.org/wiki/Covariance)**: the square of the uncertainty, and how two errors move together. `ComplexVariance` holds the variance of the real part, the <<cut 53 chars by kit>>
- **Norm**: which direction has the scale factor. `Backward` puts `1 / N` on the inverse, `Forward` puts it on the forward transform, and `Ortho` puts `1 / sqrt(N)` on both. The names are those of [NumPy](https://en.wikipedia.org/wiki/NumPy <<cut 2 chars by kit>>
- **<abbr title="A slice of work space that the caller gives to a function, because the library allocates no memory">Scratch</abbr>**: the work space that you give to a function. The `_scratch_len` functions tell its size.
- **Radix steps ([Cooley–Tukey](https://en.wikipedia.org/wiki/Cooley%E2%80%93Tukey_FFT_algorithm))**: the fast method for lengths with only the factors 2, 3 and 5.
- **[Bluestein's method](https://en.wikipedia.org/wiki/Chirp_Z-transform)**: the method for every other length. It needs more scratch.
- **[Orthogonal matrix](https://en.wikipedia.org/wiki/Orthogonal_matrix)**: a transform that keeps lengths. The `Ortho` norm makes the cosine and sine transforms of this kind.
- **<abbr title="The array is one flat slice; the last index changes fastest">C order</abbr>**: how an array with several axes sits in a slice (also called [row-major order](https://en.wikipedia.org/wiki/Row-_and_column-major_order)). `shap <<cut 33 chars by kit>>
- **<abbr title="Every platform gives the same bits, because all float functions come from the libm crate">Bit-identical</abbr>**: the same result bit for bit on every platform. The only dependency is `libm`.
- **[f32](https://en.wikipedia.org/wiki/Single-precision_floating-point_format) and [f64](https://en.wikipedia.org/wiki/Double-precision_floating-point_format)**: the two float types that the library accepts, through the trait `Float`.
- **[Nyquist frequency](https://en.wikipedia.org/wiki/Nyquist_frequency)**: the highest frequency that the samples can show, half of the sample rate. With `N` samples it is bin `N / 2`.

## How the parts fit together

The usual order of calls is: pick a length, size the scratch, transform, then label the bins.

![A flow diagram: pick a length, size the scratch buffer, call one transform, then label and arrange the output](../images/call-map.svg)

- **Plain definition and uncertainty.** [dft_direct](#dft_direct) adds up the definition term by term. It is slow, so use it for short inputs or to check a fast method. [polar](#polar) reads a result and its variance as amplitude and phase.
- **Fourier transforms of any length.** [fft](#fft) is the main function. [rfft](#rfft) is the form for real samples and [irfft](#irfft) goes back. Call [fft_scratch_len](#fft_scratch_len) first for the scratch. [next_fast_len](#next_fast_l <<cut 59 chars by kit>>
- **Cosine and sine transforms.** [real_transform](#real_transform) takes real samples and a `RealKind`. [inverse_real_transform](#inverse_real_transform) goes back. Call [real_scratch_len](#real_scratch_len) first.
- **Arrays with several axes.** [fftn](#fftn) runs the Fourier transform along the axes that you choose. [transform_axes](#transform_axes) lets each axis have its own transform. [fft_batch](#fft_batch) is for rows of unequal length. Each ha <<cut 28 chars by kit>>
- **Frequencies and shifts.** [fftfreq](#fftfreq) and [rfftfreq](#rfftfreq) list the frequency of each bin. [fftshift](#fftshift) puts the zero frequency in the middle; [ifftshift](#ifftshift) undoes it.
- **Uncertainty.** Every transform has a `_u` form: [dft_direct_u](#dft_direct_u), [fft_u](#fft_u), [rfft_u](#rfft_u), [irfft_u](#irfft_u), [real_transform_u](#real_transform_u), [fftn_u](#fftn_u), [transform_axes_u](#transform_axes_u) and  <<cut 76 chars by kit>>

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

For example, with backward normalization, `rfft` on `[1, 2, 3, 4]`, the `f32` form on `[1_f32, 2, 3, 4]`, `rfft_u` with zero standard deviations, and `rfft_ratio` on `[1_i64, 2, 3, 4]` each give `[10+0i, -2+2i, -2+0i]`. A ratio result is ex <<cut 334 chars by kit>>

## Plain definition and uncertainty

### dft_direct

**In plain words:** Finds the frequencies in a list of complex samples by the plain definition. Use it for short lists, or to check a fast method.

**Inputs:** `x`: the complex samples, from 1 to 2^32 - 1 items, all finite. `direction`: `Forward` or `Inverse`. `norm`: `Backward`, `Ortho` or `Forward`. `out`: a slice of the same length as `x`.

**Result:** `out[k]` is the scaled sum of `x[n]` times `e^(-+2 pi i n k / N)` for each `k`. `out` holds `N` complex bins.

**It fails when:** `x` is empty or has more than 2^32 - 1 items, `out` has another length than `x`, or `x` is not finite. `out` is then unchanged.

**Method:** The defining sum, with `N × N` work.

**More detail:** Each output is the sum of all samples, each rotated by an angle that depends on the bin number. The factor `c` comes from `norm`. The work grows with the square of `N`, so use [fft](#fft) for long lists. This function is th <<cut 160 chars by kit>>

**How it fits:** [fft](#fft) gives the same result much faster. [dft_direct_u](#dft_direct_u) adds uncertainties.

**Sources:** method in docs/methods/dft.md#dft_direct.

### dft_direct_u

**In plain words:** Does the work of [dft_direct](#dft_direct) and also gives the uncertainty of each result. Use it when the samples have measurement errors.

**Inputs:** `x`, `direction`, `norm` and `out` as for [dft_direct](#dft_direct). `std_dev`: one `Complex` for each 
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 56990 bytes)
