// Made from CoreDouble.swift by swift/make_float.sh. Do not edit by hand.
import CRiceMathSpectralCore

private typealias C = rm_spectralcore_c32
private typealias V = rm_spectralcore_variance32

/// The direct sum of the Fourier transform, for any length.
/// - Parameters: x: complex samples (re, im pairs).
public func dftDirect(_ x: [Float], _ direction: Direction, _ norm: Norm) throws -> [Float] {
    let a = Arena(), det = a.detail()
    let n = try ccount(x, "x")
    let xs = a.array(x), out = a.zeros(2 * n, 0.0 as Float)
    try check(rm_spectralcore_dft_direct_f32(cast(xs, C.self), n, direction.rawValue, norm.rawValue, cast(out, C.self), n, det), det)
    return read(out, 2 * n)
}

/// The direct sum of the Fourier transform, with uncertainty.
public func dftDirectU(_ x: [Float], stdDev: [Float], _ direction: Direction, _ norm: Norm) throws -> ComplexU<Float> {
    let a = Arena(), det = a.detail()
    let n = try ccount(x, "x"), sn = try ccount(stdDev, "stdDev")
    let xs = a.array(x), ss = a.array(stdDev), out = a.zeros(2 * n, 0.0 as Float), v = a.zeros(3 * n, 0.0 as Float)
    try check(rm_spectralcore_dft_direct_u_f32(cast(xs, C.self), n, cast(ss, C.self), sn, direction.rawValue, norm.rawValue,
        cast(out, C.self), n, cast(v, V.self), n, det), det)
    return ComplexU(values: read(out, 2 * n), variance: read(v, 3 * n))
}

/// The fast Fourier transform of complex samples, for any length.
public func fft(_ x: [Float], _ direction: Direction, _ norm: Norm) throws -> [Float] {
    let a = Arena(), det = a.detail()
    let n = try ccount(x, "x")
    let sl = rm_spectralcore_fft_scratch_len(n)
    let xs = a.array(x), out = a.zeros(2 * n, 0.0 as Float), sc = a.zeros(2 * sl, 0.0 as Float)
    try check(rm_spectralcore_fft_f32(cast(xs, C.self), n, direction.rawValue, norm.rawValue, cast(out, C.self), n,
        cast(sc, C.self), sl, det), det)
    return read(out, 2 * n)
}

/// The fast Fourier transform of complex samples, with uncertainty.
public func fftU(_ x: [Float], stdDev: [Float], _ direction: Direction, _ norm: Norm) throws -> ComplexU<Float> {
    let a = Arena(), det = a.detail()
    let n = try ccount(x, "x"), sn = try ccount(stdDev, "stdDev")
    let sl = rm_spectralcore_fft_scratch_len(n)
    let xs = a.array(x), ss = a.array(stdDev), out = a.zeros(2 * n, 0.0 as Float), v = a.zeros(3 * n, 0.0 as Float)
    let sc = a.zeros(2 * sl, 0.0 as Float)
    try check(rm_spectralcore_fft_u_f32(cast(xs, C.self), n, cast(ss, C.self), sn, direction.rawValue, norm.rawValue,
        cast(out, C.self), n, cast(v, V.self), n, cast(sc, C.self), sl, det), det)
    return ComplexU(values: read(out, 2 * n), variance: read(v, 3 * n))
}

/// The Fourier transform of real samples: n / 2 + 1 complex values.
public func rfft(_ x: [Float], _ norm: Norm) throws -> [Float] {
    let a = Arena(), det = a.detail()
    let n = x.count, m = n == 0 ? 0 : n / 2 + 1
    let sl = rm_spectralcore_fft_scratch_len(n)
    let xs = a.array(x), out = a.zeros(2 * m, 0.0 as Float), sc = a.zeros(2 * sl, 0.0 as Float)
    try check(rm_spectralcore_rfft_f32(xs, n, norm.rawValue, cast(out, C.self), m, cast(sc, C.self), sl, det), det)
    return read(out, 2 * m)
}

/// The Fourier transform of real samples, with uncertainty.
public func rfftU(_ x: [Float], stdDev: [Float], _ norm: Norm) throws -> ComplexU<Float> {
    let a = Arena(), det = a.detail()
    let n = x.count, m = n == 0 ? 0 : n / 2 + 1
    let sl = rm_spectralcore_fft_scratch_len(n)
    let xs = a.array(x), ss = a.array(stdDev), out = a.zeros(2 * m, 0.0 as Float), v = a.zeros(3 * m, 0.0 as Float)
    let sc = a.zeros(2 * sl, 0.0 as Float)
    try check(rm_spectralcore_rfft_u_f32(xs, n, ss, stdDev.count, norm.rawValue, cast(out, C.self), m, cast(v, V.self), m,
        cast(sc, C.self), sl, det), det)
    return ComplexU(values: read(out, 2 * m), variance: read(v, 3 * m))
}

/// The inverse of rfft: n real values from n / 2 + 1 complex values.
public func irfft(_ x: [Float], _ norm: Norm, n: Int) throws -> [Float] {
    let a = Arena(), det = a.detail()
    let m = try ccount(x, "x")
    _ = try count(n, "n")
    let sl = rm_spectralcore_fft_scratch_len(n)
    let xs = a.array(x), out = a.zeros(n, 0.0 as Float), sc = a.zeros(2 * sl, 0.0 as Float)
    try check(rm_spectralcore_irfft_f32(cast(xs, C.self), m, norm.rawValue, out, n, cast(sc, C.self), sl, det), det)
    return read(out, n)
}

/// The inverse of rfft, with uncertainty.
public func irfftU(_ x: [Float], stdDev: [Float], _ norm: Norm, n: Int) throws -> RealU<Float> {
    let a = Arena(), det = a.detail()
    let m = try ccount(x, "x"), sn = try ccount(stdDev, "stdDev")
    _ = try count(n, "n")
    let sl = rm_spectralcore_fft_scratch_len(n)
    let xs = a.array(x), ss = a.array(stdDev), out = a.zeros(n, 0.0 as Float), os = a.zeros(n, 0.0 as Float)
    let sc = a.zeros(2 * sl, 0.0 as Float)
    try check(rm_spectralcore_irfft_u_f32(cast(xs, C.self), m, cast(ss, C.self), sn, norm.rawValue, out, n, os, n,
        cast(sc, C.self), sl, det), det)
    return RealU(values: read(out, n), stdDev: read(os, n))
}

/// A real transform (cosine or sine) of the given kind.
public func realTransform(_ x: [Float], _ kind: Kind, _ norm: Norm) throws -> [Float] {
    let a = Arena(), det = a.detail()
    let n = x.count
    let sl = rm_spectralcore_real_scratch_len(n, kind.rawValue)
    let xs = a.array(x), out = a.zeros(n, 0.0 as Float), sc = a.zeros(2 * sl, 0.0 as Float)
    try check(rm_spectralcore_real_transform_f32(xs, n, kind.rawValue, norm.rawValue, out, n, cast(sc, C.self), sl, det), det)
    return read(out, n)
}

/// The inverse of a real transform of the given kind.
public func inverseRealTransform(_ x: [Float], _ kind: Kind, _ norm: Norm) throws -> [Float] {
    let a = Arena(), det = a.detail()
    let n = x.count
    let sl = rm_spectralcore_real_scratch_len(n, kind.rawValue)
    let xs = a.array(x), out = a.zeros(n, 0.0 as Float), sc = a.zeros(2 * sl, 0.0 as Float)
    try check(rm_spectralcore_inverse_real_transform_f32(xs, n, kind.rawValue, norm.rawValue, out, n, cast(sc, C.self), sl, det), det)
    return read(out, n)
}

/// A real transform, with uncertainty.
public func realTransformU(_ x: [Float], stdDev: [Float], _ kind: Kind, _ norm: Norm) throws -> RealU<Float> {
    let a = Arena(), det = a.detail()
    let n = x.count
    let sl = rm_spectralcore_real_scratch_len(n, kind.rawValue)
    let xs = a.array(x), ss = a.array(stdDev), out = a.zeros(n, 0.0 as Float), os = a.zeros(n, 0.0 as Float), sc = a.zeros(2 * sl, 0.0 as Float)
    try check(rm_spectralcore_real_transform_u_f32(xs, n, ss, stdDev.count, kind.rawValue, norm.rawValue, out, n, os, n,
        cast(sc, C.self), sl, det), det)
    return RealU(values: read(out, n), stdDev: read(os, n))
}

/// The Fourier transform over some axes of an array in C order.
public func fftn(_ x: [Float], shape: [Int], axes: [Int], _ direction: Direction, _ norm: Norm) throws -> [Float] {
    let a = Arena(), det = a.detail()
    let n = try ccount(x, "x")
    let sh = a.array(shape), ax = a.array(axes)
    let sl = rm_spectralcore_fftn_scratch_len(sh, shape.count, ax, axes.count)
    let xs = a.array(x), out = a.zeros(2 * n, 0.0 as Float), sc = a.zeros(2 * sl, 0.0 as Float)
    try check(rm_spectralcore_fftn_f32(cast(xs, C.self), n, sh, shape.count, ax, axes.count, direction.rawValue, norm.rawValue,
        cast(out, C.self), n, cast(sc, C.self), sl, det), det)
    return read(out, 2 * n)
}

/// The Fourier transform over some axes, with uncertainty.
public func fftnU(_ x: [Float], stdDev: [Float], shape: [Int], axes: [Int], _ direction: Direction,
    _ norm: Norm) throws -> ComplexU<Float> {
    let a = Arena(), det = a.detail()
    let n = try ccount(x, "x"), sn = try ccount(stdDev, "stdDev")
    let sh = a.array(shape), ax = a.array(axes)
    let sl = rm_spectralcore_fftn_scratch_len(sh, shape.count, ax, axes.count)
    let xs = a.array(x), ss = a.array(stdDev), out = a.zeros(2 * n, 0.0 as Float), v = a.zeros(3 * n, 0.0 as Float), sc = a.zeros(2 * sl, 0.0 as Float)
    try check(rm_spectralcore_fftn_u_f32(cast(xs, C.self), n, cast(ss, C.self), sn, sh, shape.count, ax, axes.count,
        direction.rawValue, norm.rawValue, cast(out, C.self), n, cast(v, V.self), n, cast(sc, C.self), sl, det), det)
    return ComplexU(values: read(out, 2 * n), variance: read(v, 3 * n))
}

/// The Fourier transform of real samples over some axes. The last axis becomes n / 2 + 1 long.
public func rfftn(_ x: [Float], shape: [Int], axes: [Int], _ norm: Norm) throws -> [Float] {
    let a = Arena(), det = a.detail()
    let n = x.count, m = try halfCount(shape, axes)
    let sh = a.array(shape), ax = a.array(axes)
    let sl = rm_spectralcore_rfftn_scratch_len(sh, shape.count, ax, axes.count)
    let xs = a.array(x), out = a.zeros(2 * m, 0.0 as Float), sc = a.zeros(2 * sl, 0.0 as Float)
    try check(rm_spectralcore_rfftn_f32(xs, n, sh, shape.count, ax, axes.count, norm.rawValue, cast(out, C.self), m,
        cast(sc, C.self), sl, det), det)
    return read(out, 2 * m)
}

/// The Fourier transform of real samples over some axes, with uncertainty.
public func rfftnU(_ x: [Float], stdDev: [Float], shape: [Int], axes: [Int], _ norm: Norm) throws -> ComplexU<Float> {
    let a = Arena(), det = a.detail()
    let n = x.count, m = try halfCount(shape, axes)
    let sh = a.array(shape), ax = a.array(axes)
    let sl = rm_spectralcore_rfftn_scratch_len(sh, shape.count, ax, axes.count)
    let xs = a.array(x), ss = a.array(stdDev), out = a.zeros(2 * m, 0.0 as Float), v = a.zeros(3 * m, 0.0 as Float), sc = a.zeros(2 * sl, 0.0 as Float)
    try check(rm_spectralcore_rfftn_u_f32(xs, n, ss, stdDev.count, sh, shape.count, ax, axes.count, norm.rawValue,
        cast(out, C.self), m, cast(v, V.self), m, cast(sc, C.self), sl, det), det)
    return ComplexU(values: read(out, 2 * m), variance: read(v, 3 * m))
}

/// The inverse of rfftn: the real array of the given shape.
public func irfftn(_ x: [Float], shape: [Int], axes: [Int], _ norm: Norm) throws -> [Float] {
    let a = Arena(), det = a.detail()
    let m = try ccount(x, "x"), n = try itemCount(shape)
    let sh = a.array(shape), ax = a.array(axes)
    let sl = rm_spectralcore_irfftn_scratch_len(sh, shape.count, ax, axes.count)
    let xs = a.array(x), out = a.zeros(n, 0.0 as Float), sc = a.zeros(2 * sl, 0.0 as Float)
    try check(rm_spectralcore_irfftn_f32(cast(xs, C.self), m, sh, shape.count, ax, axes.count, norm.rawValue, out, n,
        cast(sc, C.self), sl, det), det)
    return read(out, n)
}

/// The inverse of rfftn, with uncertainty.
public func irfftnU(_ x: [Float], stdDev: [Float], shape: [Int], axes: [Int], _ norm: Norm) throws -> RealU<Float> {
    let a = Arena(), det = a.detail()
    let m = try ccount(x, "x"), sn = try ccount(stdDev, "stdDev"), n = try itemCount(shape)
    let sh = a.array(shape), ax = a.array(axes)
    let sl = rm_spectralcore_irfftn_scratch_len(sh, shape.count, ax, axes.count)
    let xs = a.array(x), ss = a.array(stdDev), out = a.zeros(n, 0.0 as Float), os = a.zeros(n, 0.0 as Float), sc = a.zeros(2 * sl, 0.0 as Float)
    try check(rm_spectralcore_irfftn_u_f32(cast(xs, C.self), m, cast(ss, C.self), sn, sh, shape.count, ax, axes.count,
        norm.rawValue, out, n, os, n, cast(sc, C.self), sl, det), det)
    return RealU(values: read(out, n), stdDev: read(os, n))
}

/// The discrete Hartley transform.
public func hartley(_ x: [Float], _ norm: Norm) throws -> [Float] {
    let a = Arena(), det = a.detail()
    let n = x.count
    let xs = a.array(x), out = a.zeros(n, 0.0 as Float)
    try check(rm_spectralcore_hartley_f32(xs, n, norm.rawValue, out, n, det), det)
    return read(out, n)
}

/// The inverse of the discrete Hartley transform.
public func inverseHartley(_ x: [Float], _ norm: Norm) throws -> [Float] {
    let a = Arena(), det = a.detail()
    let n = x.count
    let xs = a.array(x), out = a.zeros(n, 0.0 as Float)
    try check(rm_spectralcore_inverse_hartley_f32(xs, n, norm.rawValue, out, n, det), det)
    return read(out, n)
}

/// The discrete Hartley transform, with uncertainty.
public func hartleyU(_ x: [Float], stdDev: [Float], _ norm: Norm) throws -> RealU<Float> {
    let a = Arena(), det = a.detail()
    let n = x.count
    let xs = a.array(x), ss = a.array(stdDev), out = a.zeros(n, 0.0 as Float), os = a.zeros(n, 0.0 as Float)
    try check(rm_spectralcore_hartley_u_f32(xs, n, ss, stdDev.count, norm.rawValue, out, n, os, n, det), det)
    return RealU(values: read(out, n), stdDev: read(os, n))
}

/// The modified discrete cosine transform: n / 2 values from n samples and a window of n values.
public func mdct(_ x: [Float], window: [Float]) throws -> [Float] {
    let a = Arena(), det = a.detail()
    let m = x.count / 2
    let xs = a.array(x), ws = a.array(window), out = a.zeros(m, 0.0 as Float)
    try check(rm_spectralcore_mdct_f32(xs, x.count, ws, window.count, out, m, det), det)
    return read(out, m)
}

/// The inverse of mdct: 2 n values from n values and a window of 2 n values.
public func imdct(_ x: [Float], window: [Float]) throws -> [Float] {
    let a = Arena(), det = a.detail()
    let m = 2 * x.count
    let xs = a.array(x), ws = a.array(window), out = a.zeros(m, 0.0 as Float)
    try check(rm_spectralcore_imdct_f32(xs, x.count, ws, window.count, out, m, det), det)
    return read(out, m)
}

/// The Walsh-Hadamard transform.
public func walshHadamard(_ x: [Float], _ order: Order, _ norm: Norm) throws -> [Float] {
    let a = Arena(), det = a.detail()
    let n = x.count
    let xs = a.array(x), out = a.zeros(n, 0.0 as Float)
    try check(rm_spectralcore_walsh_hadamard_f32(xs, n, order.rawValue, norm.rawValue, out, n, det), det)
    return read(out, n)
}

/// The inverse of the Walsh-Hadamard transform.
public func inverseWalshHadamard(_ x: [Float], _ order: Order, _ norm: Norm) throws -> [Float] {
    let a = Arena(), det = a.detail()
    let n = x.count
    let xs = a.array(x), out = a.zeros(n, 0.0 as Float)
    try check(rm_spectralcore_inverse_walsh_hadamard_f32(xs, n, order.rawValue, norm.rawValue, out, n, det), det)
    return read(out, n)
}

/// The sample frequencies of an fft of n samples.
public func fftfreq(_ n: Int, spacing: Float) throws -> [Float] {
    let a = Arena(), det = a.detail()
    _ = try count(n, "n")
    let out = a.zeros(n, 0.0 as Float)
    try check(rm_spectralcore_fftfreq_f32(spacing, out, n, det), det)
    return read(out, n)
}

/// The sample frequencies of an rfft of n samples.
public func rfftfreq(_ n: Int, spacing: Float) throws -> [Float] {
    let a = Arena(), det = a.detail()
    _ = try count(n, "n")
    let m = n == 0 ? 0 : n / 2 + 1
    let out = a.zeros(m, 0.0 as Float)
    try check(rm_spectralcore_rfftfreq_f32(n, spacing, out, m, det), det)
    return read(out, m)
}

/// Move the zero frequency to the middle on some axes. Returns the new array.
public func fftshift(_ x: [Float], shape: [Int], axes: [Int]) throws -> [Float] {
    let a = Arena(), det = a.detail()
    let n = try ccount(x, "x")
    let xs = a.array(x), sh = a.array(shape), ax = a.array(axes)
    try check(rm_spectralcore_fftshift_f32(cast(xs, C.self), n, sh, shape.count, ax, axes.count, det), det)
    return read(xs, 2 * n)
}

/// The inverse of fftshift. Returns the new array.
public func ifftshift(_ x: [Float], shape: [Int], axes: [Int]) throws -> [Float] {
    let a = Arena(), det = a.detail()
    let n = try ccount(x, "x")
    let xs = a.array(x), sh = a.array(shape), ax = a.array(axes)
    try check(rm_spectralcore_ifftshift_f32(cast(xs, C.self), n, sh, shape.count, ax, axes.count, det), det)
    return read(xs, 2 * n)
}

/// A different transform on each axis of an array in C order.
public func transformAxes(_ x: [Float], shape: [Int], kinds: [Axis], _ norm: Norm) throws -> [Float] {
    let a = Arena(), det = a.detail()
    let n = try ccount(x, "x")
    let sh = a.array(shape), ks = a.array(kinds.map { $0.code })
    let sl = rm_spectralcore_transform_axes_scratch_len(sh, shape.count, ks, kinds.count)
    let xs = a.array(x), out = a.zeros(2 * n, 0.0 as Float), sc = a.zeros(2 * sl, 0.0 as Float)
    try check(rm_spectralcore_transform_axes_f32(cast(xs, C.self), n, sh, shape.count, ks, kinds.count, norm.rawValue,
        cast(out, C.self), n, cast(sc, C.self), sl, det), det)
    return read(out, 2 * n)
}

/// A different transform on each axis, with uncertainty.
public func transformAxesU(_ x: [Float], stdDev: [Float], shape: [Int], kinds: [Axis],
    _ norm: Norm) throws -> ComplexU<Float> {
    let a = Arena(), det = a.detail()
    let n = try ccount(x, "x"), sn = try ccount(stdDev, "stdDev")
    let sh = a.array(shape), ks = a.array(kinds.map { $0.code })
    let sl = rm_spectralcore_transform_axes_scratch_len(sh, shape.count, ks, kinds.count)
    let xs = a.array(x), ss = a.array(stdDev), out = a.zeros(2 * n, 0.0 as Float), v = a.zeros(3 * n, 0.0 as Float), sc = a.zeros(2 * sl, 0.0 as Float)
    try check(rm_spectralcore_transform_axes_u_f32(cast(xs, C.self), n, cast(ss, C.self), sn, sh, shape.count, ks, kinds.count,
        norm.rawValue, cast(out, C.self), n, cast(v, V.self), n, cast(sc, C.self), sl, det), det)
    return ComplexU(values: read(out, 2 * n), variance: read(v, 3 * n))
}

/// Many transforms of different lengths in one call. `offsets` holds the start of each part (in complex values).
public func fftBatch(_ x: [Float], offsets: [Int], _ direction: Direction, _ norm: Norm) throws -> [Float] {
    let a = Arena(), det = a.detail()
    let n = try ccount(x, "x")
    let off = a.array(offsets)
    let sl = rm_spectralcore_fft_batch_scratch_len(off, offsets.count)
    let xs = a.array(x), out = a.zeros(2 * n, 0.0 as Float), sc = a.zeros(2 * sl, 0.0 as Float)
    try check(rm_spectralcore_fft_batch_f32(cast(xs, C.self), n, off, offsets.count, direction.rawValue, norm.rawValue,
        cast(out, C.self), n, cast(sc, C.self), sl, det), det)
    return read(out, 2 * n)
}

/// Many transforms in one call, with uncertainty.
public func fftBatchU(_ x: [Float], stdDev: [Float], offsets: [Int], _ direction: Direction,
    _ norm: Norm) throws -> ComplexU<Float> {
    let a = Arena(), det = a.detail()
    let n = try ccount(x, "x"), sn = try ccount(stdDev, "stdDev")
    let off = a.array(offsets)
    let sl = rm_spectralcore_fft_batch_scratch_len(off, offsets.count)
    let xs = a.array(x), ss = a.array(stdDev), out = a.zeros(2 * n, 0.0 as Float), v = a.zeros(3 * n, 0.0 as Float), sc = a.zeros(2 * sl, 0.0 as Float)
    try check(rm_spectralcore_fft_batch_u_f32(cast(xs, C.self), n, cast(ss, C.self), sn, off, offsets.count,
        direction.rawValue, norm.rawValue, cast(out, C.self), n, cast(v, V.self), n, cast(sc, C.self), sl, det), det)
    return ComplexU(values: read(out, 2 * n), variance: read(v, 3 * n))
}

/// Amplitude and phase of a complex value with its variances.
public func polar(re: Float, im: Float, varRe: Float, varIm: Float, covariance: Float) throws -> Polar<Float> {
    let a = Arena(), det = a.detail()
    let out = a.zeros(1, rm_spectralcore_polar32())
    try check(rm_spectralcore_polar_f32(C(re: re, im: im), V(re: varRe, im: varIm, covariance: covariance), out, det), det)
    let p = out.pointee
    return Polar(amplitude: p.amplitude, amplitudeStdDev: p.amplitude_std_dev, phase: p.phase, phaseStdDev: p.phase_std_dev)
}
