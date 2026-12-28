package com.ricemath.spectralcore.kotlin

import com.ricemath.spectralcore.SpectralCore as Jc

/** The direction of a transform: `FORWARD` or `INVERSE`. */
typealias Direction = Jc.Direction

/** The scale of a transform, with the names of numpy: `BACKWARD`, `ORTHO` or `FORWARD`. */
typealias Norm = Jc.Norm

/** The kind of a cosine or sine transform: `DCT1` to `DCT8` and `DST1` to `DST8`. */
typealias Kind = Jc.Kind

/** The order of the Walsh-Hadamard transform: `NATURAL` or `SEQUENCY`. */
typealias Order = Jc.Order

/** The transform on one axis of [transformAxes]: `NONE`, `FFT`, `IFFT`, or a cosine or sine kind. */
typealias Axis = Jc.Axis

/** The error that the library throws for a bad input. It has `kind()`, `argument()` and `reason()`. */
typealias SpectralException = com.ricemath.spectralcore.SpectralException

/** The kind of a [SpectralException]. */
typealias ErrorKind = com.ricemath.spectralcore.SpectralException.Kind

/**
 * A complex result with its uncertainty.
 *
 * @property value the values as `re, im` pairs
 * @property variance for each value: variance of the real part, variance of the imaginary part, covariance
 */
class ComplexU(val value: DoubleArray, val variance: DoubleArray)

/**
 * A complex result with its uncertainty, 32-bit form.
 *
 * @property value the values as `re, im` pairs
 * @property variance for each value: variance of the real part, variance of the imaginary part, covariance
 */
class ComplexUF(val value: FloatArray, val variance: FloatArray)

/**
 * A real result with its uncertainty.
 *
 * @property value the values
 * @property stdDev the standard uncertainty of each value, in the unit of the values
 */
class RealU(val value: DoubleArray, val stdDev: DoubleArray)

/**
 * A real result with its uncertainty, 32-bit form.
 *
 * @property value the values
 * @property stdDev the standard uncertainty of each value, in the unit of the values
 */
class RealUF(val value: FloatArray, val stdDev: FloatArray)

/**
 * Amplitude and phase with their standard uncertainties.
 *
 * @property amplitude the amplitude, in the unit of the value
 * @property amplitudeStdDev the standard uncertainty of the amplitude
 * @property phase the phase in radians
 * @property phaseStdDev the standard uncertainty of the phase in radians
 */
class Polar(val amplitude: Double, val amplitudeStdDev: Double, val phase: Double, val phaseStdDev: Double)

/**
 * Amplitude and phase with their standard uncertainties, 32-bit form.
 *
 * @property amplitude the amplitude, in the unit of the value
 * @property amplitudeStdDev the standard uncertainty of the amplitude
 * @property phase the phase in radians
 * @property phaseStdDev the standard uncertainty of the phase in radians
 */
class PolarF(val amplitude: Float, val amplitudeStdDev: Float, val phase: Float, val phaseStdDev: Float)

private fun cu(r: Jc.ComplexU) = ComplexU(r.value(), r.variance())
private fun cuf(r: Jc.ComplexUF) = ComplexUF(r.value(), r.variance())
private fun ru(r: Jc.RealU) = RealU(r.value(), r.stdDev())
private fun ruf(r: Jc.RealUF) = RealUF(r.value(), r.stdDev())

/**
 * The direct sum of the Fourier transform, any length (64-bit form).
 *
 * @param x the samples
 * @param direction forward or inverse
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun dftDirect(x: DoubleArray, direction: Direction = Direction.FORWARD, norm: Norm = Norm.BACKWARD): DoubleArray = Jc.dftDirect(x, direction, norm)

/**
 * The direct sum with output uncertainties (64-bit form).
 *
 * @param x the samples
 * @param stdDev one standard uncertainty for each sample, or one for all samples
 * @param direction forward or inverse
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun dftDirectU(x: DoubleArray, stdDev: DoubleArray, direction: Direction = Direction.FORWARD, norm: Norm = Norm.BACKWARD): ComplexU = cu(Jc.dftDirectU(x, stdDev, direction, norm))

/**
 * The fast Fourier transform, any length (64-bit form).
 *
 * @param x the samples
 * @param direction forward or inverse
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun fft(x: DoubleArray, direction: Direction = Direction.FORWARD, norm: Norm = Norm.BACKWARD): DoubleArray = Jc.fft(x, direction, norm)

/**
 * The fast Fourier transform with output uncertainties (64-bit form).
 *
 * @param x the samples
 * @param stdDev one standard uncertainty for each sample, or one for all samples
 * @param direction forward or inverse
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun fftU(x: DoubleArray, stdDev: DoubleArray, direction: Direction = Direction.FORWARD, norm: Norm = Norm.BACKWARD): ComplexU = cu(Jc.fftU(x, stdDev, direction, norm))

/**
 * The Fourier transform of real samples (64-bit form).
 *
 * @param x the samples
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun rfft(x: DoubleArray, norm: Norm = Norm.BACKWARD): DoubleArray = Jc.rfft(x, norm)

/**
 * The Fourier transform of real samples with uncertainties (64-bit form).
 *
 * @param x the samples
 * @param stdDev one standard uncertainty for each sample, or one for all samples
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun rfftU(x: DoubleArray, stdDev: DoubleArray, norm: Norm = Norm.BACKWARD): ComplexU = cu(Jc.rfftU(x, stdDev, norm))

/**
 * The inverse of rfft (64-bit form).
 *
 * @param x the samples
 * @param n the number of real values of the result
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun irfft(x: DoubleArray, n: Int, norm: Norm = Norm.BACKWARD): DoubleArray = Jc.irfft(x, norm, n)

/**
 * The inverse of rfft with uncertainties (64-bit form).
 *
 * @param x the samples
 * @param stdDev one standard uncertainty for each sample, or one for all samples
 * @param n the number of real values of the result
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun irfftU(x: DoubleArray, stdDev: DoubleArray, n: Int, norm: Norm = Norm.BACKWARD): RealU = ru(Jc.irfftU(x, stdDev, norm, n))

/**
 * A cosine or sine transform (64-bit form).
 *
 * @param x the samples
 * @param kind the kind of the transform
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun realTransform(x: DoubleArray, kind: Kind, norm: Norm = Norm.BACKWARD): DoubleArray = Jc.realTransform(x, kind, norm)

/**
 * A cosine or sine transform with uncertainties (64-bit form).
 *
 * @param x the samples
 * @param stdDev one standard uncertainty for each sample, or one for all samples
 * @param kind the kind of the transform
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun realTransformU(x: DoubleArray, stdDev: DoubleArray, kind: Kind, norm: Norm = Norm.BACKWARD): RealU = ru(Jc.realTransformU(x, stdDev, kind, norm))

/**
 * The inverse of a cosine or sine transform (64-bit form).
 *
 * @param x the samples
 * @param kind the kind of the transform
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun inverseRealTransform(x: DoubleArray, kind: Kind, norm: Norm = Norm.BACKWARD): DoubleArray = Jc.inverseRealTransform(x, kind, norm)

/**
 * The Fourier transform over some axes (64-bit form).
 *
 * @param x the samples
 * @param shape the sizes of the dimensions, in C order
 * @param axes the axes to transform
 * @param direction forward or inverse
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun fftn(x: DoubleArray, shape: IntArray, axes: IntArray, direction: Direction = Direction.FORWARD, norm: Norm = Norm.BACKWARD): DoubleArray = Jc.fftn(x, shape, axes, direction, norm)

/**
 * The Fourier transform over some axes with uncertainties (64-bit form).
 *
 * @param x the samples
 * @param stdDev one standard uncertainty for each sample, or one for all samples
 * @param shape the sizes of the dimensions, in C order
 * @param axes the axes to transform
 * @param direction forward or inverse
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun fftnU(x: DoubleArray, stdDev: DoubleArray, shape: IntArray, axes: IntArray, direction: Direction = Direction.FORWARD, norm: Norm = Norm.BACKWARD): ComplexU = cu(Jc.fftnU(x, stdDev, shape, axes, direction, norm))

/**
 * A different transform on each axis (64-bit form).
 *
 * @param x the samples
 * @param shape the sizes of the dimensions, in C order
 * @param kinds the transform of each axis
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun transformAxes(x: DoubleArray, shape: IntArray, kinds: Array<Axis>, norm: Norm = Norm.BACKWARD): DoubleArray = Jc.transformAxes(x, shape, kinds, norm)

/**
 * A different transform on each axis, with uncertainties (64-bit form).
 *
 * @param x the samples
 * @param stdDev one standard uncertainty for each sample, or one for all samples
 * @param shape the sizes of the dimensions, in C order
 * @param kinds the transform of each axis
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun transformAxesU(x: DoubleArray, stdDev: DoubleArray, shape: IntArray, kinds: Array<Axis>, norm: Norm = Norm.BACKWARD): ComplexU = cu(Jc.transformAxesU(x, stdDev, shape, kinds, norm))

/**
 * The transform of rows of unequal length (64-bit form).
 *
 * @param x the samples
 * @param offsets row i is the complex values offsets[i] to offsets[i + 1]
 * @param direction forward or inverse
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun fftBatch(x: DoubleArray, offsets: IntArray, direction: Direction = Direction.FORWARD, norm: Norm = Norm.BACKWARD): DoubleArray = Jc.fftBatch(x, offsets, direction, norm)

/**
 * The transform of rows of unequal length, with uncertainties (64-bit form).
 *
 * @param x the samples
 * @param stdDev one standard uncertainty for each sample, or one for all samples
 * @param offsets row i is the complex values offsets[i] to offsets[i + 1]
 * @param direction forward or inverse
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun fftBatchU(x: DoubleArray, stdDev: DoubleArray, offsets: IntArray, direction: Direction = Direction.FORWARD, norm: Norm = Norm.BACKWARD): ComplexU = cu(Jc.fftBatchU(x, stdDev, offsets, direction, norm))

/**
 * The `n` frequencies of a transform (64-bit form).
 *
 * @param n the number of samples
 * @param spacing the sample spacing
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun fftfreq(n: Int, spacing: Double = 1.0): DoubleArray = Jc.fftfreq(n, spacing)

/**
 * The `n / 2 + 1` frequencies of rfft (64-bit form).
 *
 * @param n the number of samples
 * @param spacing the sample spacing
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun rfftfreq(n: Int, spacing: Double = 1.0): DoubleArray = Jc.rfftfreq(n, spacing)

/**
 * A copy of x with the zero frequency in the centre (64-bit form).
 *
 * @param x the samples
 * @param shape the sizes of the dimensions, in C order
 * @param axes the axes to transform
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun fftshift(x: DoubleArray, shape: IntArray, axes: IntArray): DoubleArray = Jc.fftshift(x, shape, axes)

/**
 * The inverse of fftshift (64-bit form).
 *
 * @param x the samples
 * @param shape the sizes of the dimensions, in C order
 * @param axes the axes to transform
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun ifftshift(x: DoubleArray, shape: IntArray, axes: IntArray): DoubleArray = Jc.ifftshift(x, shape, axes)

/**
 * Amplitude and phase of a complex value with standard uncertainties (64-bit form).
 *
 * @param re the real part
 * @param im the imaginary part
 * @param varRe the variance of the real part
 * @param varIm the variance of the imaginary part
 * @param covariance the covariance of the two parts
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun polar(re: Double, im: Double, varRe: Double, varIm: Double, covariance: Double = 0.0): Polar =
    Jc.polar(re, im, varRe, varIm, covariance).let { Polar(it.amplitude(), it.amplitudeStdDev(), it.phase(), it.phaseStdDev()) }

/**
 * The half spectrum of real samples over some axes (64-bit form).
 *
 * @param x the samples
 * @param shape the sizes of the dimensions, in C order
 * @param axes the axes to transform
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun rfftn(x: DoubleArray, shape: IntArray, axes: IntArray, norm: Norm = Norm.BACKWARD): DoubleArray = Jc.rfftn(x, shape, axes, norm)

/**
 * The half spectrum over some axes, with uncertainties (64-bit form).
 *
 * @param x the samples
 * @param stdDev one standard uncertainty for each sample, or one for all samples
 * @param shape the sizes of the dimensions, in C order
 * @param axes the axes to transform
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun rfftnU(x: DoubleArray, stdDev: DoubleArray, shape: IntArray, axes: IntArray, norm: Norm = Norm.BACKWARD): ComplexU = cu(Jc.rfftnU(x, stdDev, shape, axes, norm))

/**
 * The inverse of rfftn (64-bit form).
 *
 * @param x the samples
 * @param shape the shape of the real result
 * @param axes the axes to transform
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun irfftn(x: DoubleArray, shape: IntArray, axes: IntArray, norm: Norm = Norm.BACKWARD): DoubleArray = Jc.irfftn(x, shape, axes, norm)

/**
 * The inverse of rfftn with uncertainties (64-bit form).
 *
 * @param x the samples
 * @param stdDev one standard uncertainty for each sample, or one for all samples
 * @param shape the shape of the real result
 * @param axes the axes to transform
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun irfftnU(x: DoubleArray, stdDev: DoubleArray, shape: IntArray, axes: IntArray, norm: Norm = Norm.BACKWARD): RealU = ru(Jc.irfftnU(x, stdDev, shape, axes, norm))

/**
 * The real Hartley transform (64-bit form).
 *
 * @param x the samples
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun hartley(x: DoubleArray, norm: Norm = Norm.BACKWARD): DoubleArray = Jc.hartley(x, norm)

/**
 * The inverse Hartley transform (64-bit form).
 *
 * @param x the samples
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun inverseHartley(x: DoubleArray, norm: Norm = Norm.BACKWARD): DoubleArray = Jc.inverseHartley(x, norm)

/**
 * The Hartley transform with uncertainties (64-bit form).
 *
 * @param x the samples
 * @param stdDev one standard uncertainty for each sample, or one for all samples
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun hartleyU(x: DoubleArray, stdDev: DoubleArray, norm: Norm = Norm.BACKWARD): RealU = ru(Jc.hartleyU(x, stdDev, norm))

/**
 * The modified discrete cosine transform (64-bit form).
 *
 * @param x the samples
 * @param window the window, 2n values; it is the caller's
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun mdct(x: DoubleArray, window: DoubleArray): DoubleArray = Jc.mdct(x, window)

/**
 * The inverse modified discrete cosine transform (64-bit form).
 *
 * @param x the samples
 * @param window the window, 2n values; it is the caller's
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun imdct(x: DoubleArray, window: DoubleArray): DoubleArray = Jc.imdct(x, window)

/**
 * The Walsh-Hadamard transform (64-bit form).
 *
 * @param x the samples
 * @param order natural or sequency order
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun walshHadamard(x: DoubleArray, order: Order = Order.NATURAL, norm: Norm = Norm.BACKWARD): DoubleArray = Jc.walshHadamard(x, order, norm)

/**
 * The inverse Walsh-Hadamard transform (64-bit form).
 *
 * @param x the samples
 * @param order natural or sequency order
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun inverseWalshHadamard(x: DoubleArray, order: Order = Order.NATURAL, norm: Norm = Norm.BACKWARD): DoubleArray = Jc.inverseWalshHadamard(x, order, norm)

/**
 * The next length that is a product of 2, 3 and 5 and is not less than `n`.
 *
 * @param n the length
 * @return the fast length
 * @throws SpectralException when the library rejects an input
 */
fun nextFastLen(n: Long): Long = Jc.nextFastLen(n)

/**
 * The direct sum of the Fourier transform, any length (32-bit form).
 *
 * @param x the samples
 * @param direction forward or inverse
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun dftDirect(x: FloatArray, direction: Direction = Direction.FORWARD, norm: Norm = Norm.BACKWARD): FloatArray = Jc.dftDirect(x, direction, norm)

/**
 * The direct sum with output uncertainties (32-bit form).
 *
 * @param x the samples
 * @param stdDev one standard uncertainty for each sample, or one for all samples
 * @param direction forward or inverse
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun dftDirectU(x: FloatArray, stdDev: FloatArray, direction: Direction = Direction.FORWARD, norm: Norm = Norm.BACKWARD): ComplexUF = cuf(Jc.dftDirectU(x, stdDev, direction, norm))

/**
 * The fast Fourier transform, any length (32-bit form).
 *
 * @param x the samples
 * @param direction forward or inverse
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun fft(x: FloatArray, direction: Direction = Direction.FORWARD, norm: Norm = Norm.BACKWARD): FloatArray = Jc.fft(x, direction, norm)

/**
 * The fast Fourier transform with output uncertainties (32-bit form).
 *
 * @param x the samples
 * @param stdDev one standard uncertainty for each sample, or one for all samples
 * @param direction forward or inverse
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun fftU(x: FloatArray, stdDev: FloatArray, direction: Direction = Direction.FORWARD, norm: Norm = Norm.BACKWARD): ComplexUF = cuf(Jc.fftU(x, stdDev, direction, norm))

/**
 * The Fourier transform of real samples (32-bit form).
 *
 * @param x the samples
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun rfft(x: FloatArray, norm: Norm = Norm.BACKWARD): FloatArray = Jc.rfft(x, norm)

/**
 * The Fourier transform of real samples with uncertainties (32-bit form).
 *
 * @param x the samples
 * @param stdDev one standard uncertainty for each sample, or one for all samples
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun rfftU(x: FloatArray, stdDev: FloatArray, norm: Norm = Norm.BACKWARD): ComplexUF = cuf(Jc.rfftU(x, stdDev, norm))

/**
 * The inverse of rfft (32-bit form).
 *
 * @param x the samples
 * @param n the number of real values of the result
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun irfft(x: FloatArray, n: Int, norm: Norm = Norm.BACKWARD): FloatArray = Jc.irfft(x, norm, n)

/**
 * The inverse of rfft with uncertainties (32-bit form).
 *
 * @param x the samples
 * @param stdDev one standard uncertainty for each sample, or one for all samples
 * @param n the number of real values of the result
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun irfftU(x: FloatArray, stdDev: FloatArray, n: Int, norm: Norm = Norm.BACKWARD): RealUF = ruf(Jc.irfftU(x, stdDev, norm, n))

/**
 * A cosine or sine transform (32-bit form).
 *
 * @param x the samples
 * @param kind the kind of the transform
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun realTransform(x: FloatArray, kind: Kind, norm: Norm = Norm.BACKWARD): FloatArray = Jc.realTransform(x, kind, norm)

/**
 * A cosine or sine transform with uncertainties (32-bit form).
 *
 * @param x the samples
 * @param stdDev one standard uncertainty for each sample, or one for all samples
 * @param kind the kind of the transform
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun realTransformU(x: FloatArray, stdDev: FloatArray, kind: Kind, norm: Norm = Norm.BACKWARD): RealUF = ruf(Jc.realTransformU(x, stdDev, kind, norm))

/**
 * The inverse of a cosine or sine transform (32-bit form).
 *
 * @param x the samples
 * @param kind the kind of the transform
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun inverseRealTransform(x: FloatArray, kind: Kind, norm: Norm = Norm.BACKWARD): FloatArray = Jc.inverseRealTransform(x, kind, norm)

/**
 * The Fourier transform over some axes (32-bit form).
 *
 * @param x the samples
 * @param shape the sizes of the dimensions, in C order
 * @param axes the axes to transform
 * @param direction forward or inverse
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun fftn(x: FloatArray, shape: IntArray, axes: IntArray, direction: Direction = Direction.FORWARD, norm: Norm = Norm.BACKWARD): FloatArray = Jc.fftn(x, shape, axes, direction, norm)

/**
 * The Fourier transform over some axes with uncertainties (32-bit form).
 *
 * @param x the samples
 * @param stdDev one standard uncertainty for each sample, or one for all samples
 * @param shape the sizes of the dimensions, in C order
 * @param axes the axes to transform
 * @param direction forward or inverse
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun fftnU(x: FloatArray, stdDev: FloatArray, shape: IntArray, axes: IntArray, direction: Direction = Direction.FORWARD, norm: Norm = Norm.BACKWARD): ComplexUF = cuf(Jc.fftnU(x, stdDev, shape, axes, direction, norm))

/**
 * A different transform on each axis (32-bit form).
 *
 * @param x the samples
 * @param shape the sizes of the dimensions, in C order
 * @param kinds the transform of each axis
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun transformAxes(x: FloatArray, shape: IntArray, kinds: Array<Axis>, norm: Norm = Norm.BACKWARD): FloatArray = Jc.transformAxes(x, shape, kinds, norm)

/**
 * A different transform on each axis, with uncertainties (32-bit form).
 *
 * @param x the samples
 * @param stdDev one standard uncertainty for each sample, or one for all samples
 * @param shape the sizes of the dimensions, in C order
 * @param kinds the transform of each axis
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun transformAxesU(x: FloatArray, stdDev: FloatArray, shape: IntArray, kinds: Array<Axis>, norm: Norm = Norm.BACKWARD): ComplexUF = cuf(Jc.transformAxesU(x, stdDev, shape, kinds, norm))

/**
 * The transform of rows of unequal length (32-bit form).
 *
 * @param x the samples
 * @param offsets row i is the complex values offsets[i] to offsets[i + 1]
 * @param direction forward or inverse
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun fftBatch(x: FloatArray, offsets: IntArray, direction: Direction = Direction.FORWARD, norm: Norm = Norm.BACKWARD): FloatArray = Jc.fftBatch(x, offsets, direction, norm)

/**
 * The transform of rows of unequal length, with uncertainties (32-bit form).
 *
 * @param x the samples
 * @param stdDev one standard uncertainty for each sample, or one for all samples
 * @param offsets row i is the complex values offsets[i] to offsets[i + 1]
 * @param direction forward or inverse
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun fftBatchU(x: FloatArray, stdDev: FloatArray, offsets: IntArray, direction: Direction = Direction.FORWARD, norm: Norm = Norm.BACKWARD): ComplexUF = cuf(Jc.fftBatchU(x, stdDev, offsets, direction, norm))

/**
 * The `n` frequencies of a transform (32-bit form).
 *
 * @param n the number of samples
 * @param spacing the sample spacing
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun fftfreq(n: Int, spacing: Float): FloatArray = Jc.fftfreq(n, spacing)

/**
 * The `n / 2 + 1` frequencies of rfft (32-bit form).
 *
 * @param n the number of samples
 * @param spacing the sample spacing
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun rfftfreq(n: Int, spacing: Float): FloatArray = Jc.rfftfreq(n, spacing)

/**
 * A copy of x with the zero frequency in the centre (32-bit form).
 *
 * @param x the samples
 * @param shape the sizes of the dimensions, in C order
 * @param axes the axes to transform
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun fftshift(x: FloatArray, shape: IntArray, axes: IntArray): FloatArray = Jc.fftshift(x, shape, axes)

/**
 * The inverse of fftshift (32-bit form).
 *
 * @param x the samples
 * @param shape the sizes of the dimensions, in C order
 * @param axes the axes to transform
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun ifftshift(x: FloatArray, shape: IntArray, axes: IntArray): FloatArray = Jc.ifftshift(x, shape, axes)

/**
 * Amplitude and phase of a complex value with standard uncertainties (32-bit form).
 *
 * @param re the real part
 * @param im the imaginary part
 * @param varRe the variance of the real part
 * @param varIm the variance of the imaginary part
 * @param covariance the covariance of the two parts
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun polar(re: Float, im: Float, varRe: Float, varIm: Float, covariance: Float): PolarF =
    Jc.polar(re, im, varRe, varIm, covariance).let { PolarF(it.amplitude(), it.amplitudeStdDev(), it.phase(), it.phaseStdDev()) }

/**
 * The half spectrum of real samples over some axes (32-bit form).
 *
 * @param x the samples
 * @param shape the sizes of the dimensions, in C order
 * @param axes the axes to transform
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun rfftn(x: FloatArray, shape: IntArray, axes: IntArray, norm: Norm = Norm.BACKWARD): FloatArray = Jc.rfftn(x, shape, axes, norm)

/**
 * The half spectrum over some axes, with uncertainties (32-bit form).
 *
 * @param x the samples
 * @param stdDev one standard uncertainty for each sample, or one for all samples
 * @param shape the sizes of the dimensions, in C order
 * @param axes the axes to transform
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun rfftnU(x: FloatArray, stdDev: FloatArray, shape: IntArray, axes: IntArray, norm: Norm = Norm.BACKWARD): ComplexUF = cuf(Jc.rfftnU(x, stdDev, shape, axes, norm))

/**
 * The inverse of rfftn (32-bit form).
 *
 * @param x the samples
 * @param shape the shape of the real result
 * @param axes the axes to transform
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun irfftn(x: FloatArray, shape: IntArray, axes: IntArray, norm: Norm = Norm.BACKWARD): FloatArray = Jc.irfftn(x, shape, axes, norm)

/**
 * The inverse of rfftn with uncertainties (32-bit form).
 *
 * @param x the samples
 * @param stdDev one standard uncertainty for each sample, or one for all samples
 * @param shape the shape of the real result
 * @param axes the axes to transform
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun irfftnU(x: FloatArray, stdDev: FloatArray, shape: IntArray, axes: IntArray, norm: Norm = Norm.BACKWARD): RealUF = ruf(Jc.irfftnU(x, stdDev, shape, axes, norm))

/**
 * The real Hartley transform (32-bit form).
 *
 * @param x the samples
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun hartley(x: FloatArray, norm: Norm = Norm.BACKWARD): FloatArray = Jc.hartley(x, norm)

/**
 * The inverse Hartley transform (32-bit form).
 *
 * @param x the samples
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun inverseHartley(x: FloatArray, norm: Norm = Norm.BACKWARD): FloatArray = Jc.inverseHartley(x, norm)

/**
 * The Hartley transform with uncertainties (32-bit form).
 *
 * @param x the samples
 * @param stdDev one standard uncertainty for each sample, or one for all samples
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun hartleyU(x: FloatArray, stdDev: FloatArray, norm: Norm = Norm.BACKWARD): RealUF = ruf(Jc.hartleyU(x, stdDev, norm))

/**
 * The modified discrete cosine transform (32-bit form).
 *
 * @param x the samples
 * @param window the window, 2n values; it is the caller's
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun mdct(x: FloatArray, window: FloatArray): FloatArray = Jc.mdct(x, window)

/**
 * The inverse modified discrete cosine transform (32-bit form).
 *
 * @param x the samples
 * @param window the window, 2n values; it is the caller's
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun imdct(x: FloatArray, window: FloatArray): FloatArray = Jc.imdct(x, window)

/**
 * The Walsh-Hadamard transform (32-bit form).
 *
 * @param x the samples
 * @param order natural or sequency order
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun walshHadamard(x: FloatArray, order: Order = Order.NATURAL, norm: Norm = Norm.BACKWARD): FloatArray = Jc.walshHadamard(x, order, norm)

/**
 * The inverse Walsh-Hadamard transform (32-bit form).
 *
 * @param x the samples
 * @param order natural or sequency order
 * @param norm the scale
 * @return the result
 * @throws SpectralException when the library rejects an input
 */
fun inverseWalshHadamard(x: FloatArray, order: Order = Order.NATURAL, norm: Norm = Norm.BACKWARD): FloatArray = Jc.inverseWalshHadamard(x, order, norm)
