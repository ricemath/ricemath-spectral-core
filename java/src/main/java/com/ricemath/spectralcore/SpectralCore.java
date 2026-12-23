package com.ricemath.spectralcore;

/**
 * Fourier, cosine and sine transforms with exact output uncertainties.
 *
 * <p>A complex array holds the real and the imaginary part of each value one after the other:
 * {@code {re0, im0, re1, im1, ...}}. A method with the end {@code U} also takes a standard
 * uncertainty for each sample and returns the uncertainty of each result. A method that has a
 * {@code float} overload uses the 32-bit form of the C library. Each method is safe to call from
 * more than one thread. A bad input throws {@link SpectralException}.
 */
public final class SpectralCore {
    private SpectralCore() {
    }

    /** The direction of a Fourier transform. */
    public enum Direction {
        /** The forward transform. */
        FORWARD(0),
        /** The inverse transform. */
        INVERSE(1);

        final int code;

        Direction(int code) {
            this.code = code;
        }
    }

    /** The scale of a transform, with the names of numpy. */
    public enum Norm {
        /** No scale on the forward transform. */
        BACKWARD(0),
        /** Scale by one over the square root of n both ways. */
        ORTHO(1),
        /** No scale on the inverse transform. */
        FORWARD(2);

        final int code;

        Norm(int code) {
            this.code = code;
        }
    }

    /** The kind of a cosine or sine transform. */
    public enum Kind {
        /** Cosine transform type 1. */
        DCT1(0),
        /** Cosine transform type 2. */
        DCT2(1),
        /** Cosine transform type 3. */
        DCT3(2),
        /** Cosine transform type 4. */
        DCT4(3),
        /** Sine transform type 1. */
        DST1(4),
        /** Sine transform type 2. */
        DST2(5),
        /** Sine transform type 3. */
        DST3(6),
        /** Sine transform type 4. */
        DST4(7),
        /** Cosine transform type 5. */
        DCT5(8),
        /** Cosine transform type 6. */
        DCT6(9),
        /** Cosine transform type 7. */
        DCT7(10),
        /** Cosine transform type 8. */
        DCT8(11),
        /** Sine transform type 5. */
        DST5(12),
        /** Sine transform type 6. */
        DST6(13),
        /** Sine transform type 7. */
        DST7(14),
        /** Sine transform type 8. */
        DST8(15);

        final int code;

        Kind(int code) {
            this.code = code;
        }
    }

    /** The row order of the Walsh-Hadamard transform. */
    public enum Order {
        /** Natural (Hadamard) order. */
        NATURAL(0),
        /** Sequency (Walsh) order. */
        SEQUENCY(1);

        final int code;

        Order(int code) {
            this.code = code;
        }
    }

    /** What {@code transformAxes} does on one axis. */
    public enum Axis {
        /** No transform. */
        NONE(0),
        /** Forward Fourier transform. */
        FFT(1),
        /** Inverse Fourier transform. */
        IFFT(2),
        /** Cosine transform type 1. */
        DCT1(3),
        /** Cosine transform type 2. */
        DCT2(4),
        /** Cosine transform type 3. */
        DCT3(5),
        /** Cosine transform type 4. */
        DCT4(6),
        /** Sine transform type 1. */
        DST1(7),
        /** Sine transform type 2. */
        DST2(8),
        /** Sine transform type 3. */
        DST3(9),
        /** Sine transform type 4. */
        DST4(10);

        final int code;

        Axis(int code) {
            this.code = code;
        }
    }

    /**
     * A complex result with its uncertainty.
     *
     * @param value the values, as {@code re, im} pairs
     * @param variance for each value: variance of the real part, of the imaginary part and the covariance
     */
    public record ComplexU(double[] value, double[] variance) {
    }

    /**
     * A complex result with its uncertainty, 32-bit form.
     *
     * @param value the values, as {@code re, im} pairs
     * @param variance for each value: variance of the real part, of the imaginary part and the covariance
     */
    public record ComplexUF(float[] value, float[] variance) {
    }

    /**
     * A real result with its uncertainty.
     *
     * @param value the values
     * @param stdDev the standard uncertainty of each value
     */
    public record RealU(double[] value, double[] stdDev) {
    }

    /**
     * A real result with its uncertainty, 32-bit form.
     *
     * @param value the values
     * @param stdDev the standard uncertainty of each value
     */
    public record RealUF(float[] value, float[] stdDev) {
    }

    /**
     * Amplitude and phase with their standard uncertainties.
     *
     * @param amplitude the amplitude, in the unit of the value
     * @param amplitudeStdDev the standard uncertainty of the amplitude
     * @param phase the phase in radians
     * @param phaseStdDev the standard uncertainty of the phase in radians
     */
    public record Polar(double amplitude, double amplitudeStdDev, double phase, double phaseStdDev) {
    }

    /**
     * Amplitude and phase with their standard uncertainties, 32-bit form.
     *
     * @param amplitude the amplitude, in the unit of the value
     * @param amplitudeStdDev the standard uncertainty of the amplitude
     * @param phase the phase in radians
     * @param phaseStdDev the standard uncertainty of the phase in radians
     */
    public record PolarF(float amplitude, float amplitudeStdDev, float phase, float phaseStdDev) {
    }

    /**
     * The direct sum of the Fourier transform, for any length.
     *
     * @param x the samples (complex: re, im pairs)
     * @param direction forward or inverse
     * @param norm the scale
     * @return the transformed values (re, im pairs)
     * @throws SpectralException when the library rejects an input
     */
    public static double[] dftDirect(double[] x, Direction direction, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * n * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_dft_direct", xs, (long) n, direction.code, norm.code, out, (long) n, det), det);
            return Ffi.doubles(out, 2L * n);
        }
    }

    /**
     * The direct sum of the Fourier transform, for any length. With uncertainty.
     *
     * @param x the samples (complex: re, im pairs)
     * @param stdDev one standard uncertainty for each sample, or one for all samples; complex: re, im pairs
     * @param direction forward or inverse
     * @param norm the scale
     * @return the values and their variances
     * @throws SpectralException when the library rejects an input
     */
    public static ComplexU dftDirectU(double[] x, double[] stdDev, Direction direction, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            int sn = Ffi.complexCount(stdDev, "stdDev");
            java.lang.foreign.MemorySegment ss = Ffi.of(a, stdDev);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * n * 8);
            java.lang.foreign.MemorySegment var = Ffi.zeros(a, 3L * n * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_dft_direct_u", xs, (long) n, ss, (long) sn, direction.code, norm.code, out, (long) n, var, (long) n, det), det);
            return new ComplexU(Ffi.doubles(out, 2L * n), Ffi.doubles(var, 3L * n));
        }
    }

    /**
     * The fast Fourier transform of complex samples, for any length.
     *
     * @param x the samples (complex: re, im pairs)
     * @param direction forward or inverse
     * @param norm the scale
     * @return the transformed values (re, im pairs)
     * @throws SpectralException when the library rejects an input
     */
    public static double[] fft(double[] x, Direction direction, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * n * 8);
            long sl = Ffi.size("rm_spectralcore_fft_scratch_len", (long) n);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_fft", xs, (long) n, direction.code, norm.code, out, (long) n, sc, sl, det), det);
            return Ffi.doubles(out, 2L * n);
        }
    }

    /**
     * The fast Fourier transform of complex samples, for any length. With uncertainty.
     *
     * @param x the samples (complex: re, im pairs)
     * @param stdDev one standard uncertainty for each sample, or one for all samples; complex: re, im pairs
     * @param direction forward or inverse
     * @param norm the scale
     * @return the values and their variances
     * @throws SpectralException when the library rejects an input
     */
    public static ComplexU fftU(double[] x, double[] stdDev, Direction direction, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            int sn = Ffi.complexCount(stdDev, "stdDev");
            java.lang.foreign.MemorySegment ss = Ffi.of(a, stdDev);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * n * 8);
            java.lang.foreign.MemorySegment var = Ffi.zeros(a, 3L * n * 8);
            long sl = Ffi.size("rm_spectralcore_fft_scratch_len", (long) n);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_fft_u", xs, (long) n, ss, (long) sn, direction.code, norm.code, out, (long) n, var, (long) n, sc, sl, det), det);
            return new ComplexU(Ffi.doubles(out, 2L * n), Ffi.doubles(var, 3L * n));
        }
    }

    /**
     * The Fourier transform of real samples. The result has n / 2 + 1 values.
     *
     * @param x the real samples
     * @param norm the scale
     * @return the transformed values (re, im pairs)
     * @throws SpectralException when the library rejects an input
     */
    public static double[] rfft(double[] x, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = x.length;
            int m = n == 0 ? 0 : n / 2 + 1;
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * m * 8);
            long sl = Ffi.size("rm_spectralcore_fft_scratch_len", (long) n);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_rfft", xs, (long) n, norm.code, out, (long) m, sc, sl, det), det);
            return Ffi.doubles(out, 2L * m);
        }
    }

    /**
     * The Fourier transform of real samples. The result has n / 2 + 1 values. With uncertainty.
     *
     * @param x the real samples
     * @param stdDev one standard uncertainty for each sample, or one for all
     * @param norm the scale
     * @return the values and their variances
     * @throws SpectralException when the library rejects an input
     */
    public static ComplexU rfftU(double[] x, double[] stdDev, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = x.length;
            int m = n == 0 ? 0 : n / 2 + 1;
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment ss = Ffi.of(a, stdDev);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * m * 8);
            java.lang.foreign.MemorySegment var = Ffi.zeros(a, 3L * m * 8);
            long sl = Ffi.size("rm_spectralcore_fft_scratch_len", (long) n);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_rfft_u", xs, (long) n, ss, (long) stdDev.length, norm.code, out, (long) m, var, (long) m, sc, sl, det), det);
            return new ComplexU(Ffi.doubles(out, 2L * m), Ffi.doubles(var, 3L * m));
        }
    }

    /**
     * The inverse of rfft: n real values from n / 2 + 1 complex values.
     *
     * @param x the n / 2 + 1 complex values (re, im pairs)
     * @param norm the scale
     * @param n the number of real values in the result
     * @return the real values
     * @throws SpectralException when the library rejects an input
     */
    public static double[] irfft(double[] x, Norm norm, int n) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int m = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            Ffi.count(n, "n");
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) n * 8);
            long sl = Ffi.size("rm_spectralcore_fft_scratch_len", (long) n);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_irfft", xs, (long) m, norm.code, out, (long) n, sc, sl, det), det);
            return Ffi.doubles(out, n);
        }
    }

    /**
     * The inverse of rfft: n real values from n / 2 + 1 complex values. With uncertainty.
     *
     * @param x the n / 2 + 1 complex values (re, im pairs)
     * @param stdDev one standard uncertainty for each sample, or one for all samples; complex: re, im pairs
     * @param norm the scale
     * @param n the number of real values in the result
     * @return the real values and their standard uncertainties
     * @throws SpectralException when the library rejects an input
     */
    public static RealU irfftU(double[] x, double[] stdDev, Norm norm, int n) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int m = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            int sn = Ffi.complexCount(stdDev, "stdDev");
            java.lang.foreign.MemorySegment ss = Ffi.of(a, stdDev);
            Ffi.count(n, "n");
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) n * 8);
            java.lang.foreign.MemorySegment os = Ffi.zeros(a, (long) n * 8);
            long sl = Ffi.size("rm_spectralcore_fft_scratch_len", (long) n);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_irfft_u", xs, (long) m, ss, (long) sn, norm.code, out, (long) n, os, (long) n, sc, sl, det), det);
            return new RealU(Ffi.doubles(out, n), Ffi.doubles(os, n));
        }
    }

    /**
     * The cosine or sine transform.
     *
     * @param x the real samples
     * @param kind the cosine or sine kind
     * @param norm the scale
     * @return the real values
     * @throws SpectralException when the library rejects an input
     */
    public static double[] realTransform(double[] x, Kind kind, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = x.length;
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) n * 8);
            long sl = Ffi.size("rm_spectralcore_real_scratch_len", (long) n, kind.code);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_real_transform", xs, (long) n, kind.code, norm.code, out, (long) n, sc, sl, det), det);
            return Ffi.doubles(out, n);
        }
    }

    /**
     * The cosine or sine transform. With uncertainty.
     *
     * @param x the real samples
     * @param stdDev one standard uncertainty for each sample, or one for all
     * @param kind the cosine or sine kind
     * @param norm the scale
     * @return the real values and their standard uncertainties
     * @throws SpectralException when the library rejects an input
     */
    public static RealU realTransformU(double[] x, double[] stdDev, Kind kind, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = x.length;
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment ss = Ffi.of(a, stdDev);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) n * 8);
            java.lang.foreign.MemorySegment os = Ffi.zeros(a, (long) n * 8);
            long sl = Ffi.size("rm_spectralcore_real_scratch_len", (long) n, kind.code);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_real_transform_u", xs, (long) n, ss, (long) stdDev.length, kind.code, norm.code, out, (long) n, os, (long) n, sc, sl, det), det);
            return new RealU(Ffi.doubles(out, n), Ffi.doubles(os, n));
        }
    }

    /**
     * The inverse cosine or sine transform.
     *
     * @param x the real samples
     * @param kind the cosine or sine kind
     * @param norm the scale
     * @return the real values
     * @throws SpectralException when the library rejects an input
     */
    public static double[] inverseRealTransform(double[] x, Kind kind, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = x.length;
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) n * 8);
            long sl = Ffi.size("rm_spectralcore_real_scratch_len", (long) n, kind.code);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_inverse_real_transform", xs, (long) n, kind.code, norm.code, out, (long) n, sc, sl, det), det);
            return Ffi.doubles(out, n);
        }
    }

    /**
     * The Fourier transform over some axes of an array in C order.
     *
     * @param x the samples (complex: re, im pairs)
     * @param shape the size of each dimension, in C order
     * @param axes the dimensions to transform
     * @param direction forward or inverse
     * @param norm the scale
     * @return the transformed values (re, im pairs)
     * @throws SpectralException when the library rejects an input
     */
    public static double[] fftn(double[] x, int[] shape, int[] axes, Direction direction, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment sh = Ffi.sizes(a, shape);
            java.lang.foreign.MemorySegment ax = Ffi.sizes(a, axes);
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * n * 8);
            long sl = Ffi.size("rm_spectralcore_fftn_scratch_len", sh, (long) shape.length, ax, (long) axes.length);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_fftn", xs, (long) n, sh, (long) shape.length, ax, (long) axes.length, direction.code, norm.code, out, (long) n, sc, sl, det), det);
            return Ffi.doubles(out, 2L * n);
        }
    }

    /**
     * The Fourier transform over some axes of an array in C order. With uncertainty.
     *
     * @param x the samples (complex: re, im pairs)
     * @param stdDev one standard uncertainty for each sample, or one for all samples; complex: re, im pairs
     * @param shape the size of each dimension, in C order
     * @param axes the dimensions to transform
     * @param direction forward or inverse
     * @param norm the scale
     * @return the values and their variances
     * @throws SpectralException when the library rejects an input
     */
    public static ComplexU fftnU(double[] x, double[] stdDev, int[] shape, int[] axes, Direction direction, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment sh = Ffi.sizes(a, shape);
            java.lang.foreign.MemorySegment ax = Ffi.sizes(a, axes);
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            int sn = Ffi.complexCount(stdDev, "stdDev");
            java.lang.foreign.MemorySegment ss = Ffi.of(a, stdDev);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * n * 8);
            java.lang.foreign.MemorySegment var = Ffi.zeros(a, 3L * n * 8);
            long sl = Ffi.size("rm_spectralcore_fftn_scratch_len", sh, (long) shape.length, ax, (long) axes.length);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_fftn_u", xs, (long) n, ss, (long) sn, sh, (long) shape.length, ax, (long) axes.length, direction.code, norm.code, out, (long) n, var, (long) n, sc, sl, det), det);
            return new ComplexU(Ffi.doubles(out, 2L * n), Ffi.doubles(var, 3L * n));
        }
    }

    /**
     * A different transform on each axis of an array in C order.
     *
     * @param x the samples (complex: re, im pairs)
     * @param shape the size of each dimension, in C order
     * @param kinds what to do on each dimension
     * @param norm the scale
     * @return the transformed values (re, im pairs)
     * @throws SpectralException when the library rejects an input
     */
    public static double[] transformAxes(double[] x, int[] shape, Axis[] kinds, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment sh = Ffi.sizes(a, shape);
            java.lang.foreign.MemorySegment ks = Ffi.axisCodes(a, kinds);
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * n * 8);
            long sl = Ffi.size("rm_spectralcore_transform_axes_scratch_len", sh, (long) shape.length, ks, (long) kinds.length);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_transform_axes", xs, (long) n, sh, (long) shape.length, ks, (long) kinds.length, norm.code, out, (long) n, sc, sl, det), det);
            return Ffi.doubles(out, 2L * n);
        }
    }

    /**
     * A different transform on each axis of an array in C order. With uncertainty.
     *
     * @param x the samples (complex: re, im pairs)
     * @param stdDev one standard uncertainty for each sample, or one for all samples; complex: re, im pairs
     * @param shape the size of each dimension, in C order
     * @param kinds what to do on each dimension
     * @param norm the scale
     * @return the values and their variances
     * @throws SpectralException when the library rejects an input
     */
    public static ComplexU transformAxesU(double[] x, double[] stdDev, int[] shape, Axis[] kinds, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment sh = Ffi.sizes(a, shape);
            java.lang.foreign.MemorySegment ks = Ffi.axisCodes(a, kinds);
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            int sn = Ffi.complexCount(stdDev, "stdDev");
            java.lang.foreign.MemorySegment ss = Ffi.of(a, stdDev);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * n * 8);
            java.lang.foreign.MemorySegment var = Ffi.zeros(a, 3L * n * 8);
            long sl = Ffi.size("rm_spectralcore_transform_axes_scratch_len", sh, (long) shape.length, ks, (long) kinds.length);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_transform_axes_u", xs, (long) n, ss, (long) sn, sh, (long) shape.length, ks, (long) kinds.length, norm.code, out, (long) n, var, (long) n, sc, sl, det), det);
            return new ComplexU(Ffi.doubles(out, 2L * n), Ffi.doubles(var, 3L * n));
        }
    }

    /**
     * The Fourier transform of rows of unequal length.
     *
     * @param x the samples (complex: re, im pairs)
     * @param offsets row i is the complex values offsets[i] to offsets[i + 1]
     * @param direction forward or inverse
     * @param norm the scale
     * @return the transformed values (re, im pairs)
     * @throws SpectralException when the library rejects an input
     */
    public static double[] fftBatch(double[] x, int[] offsets, Direction direction, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment off = Ffi.sizes(a, offsets);
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * n * 8);
            long sl = Ffi.size("rm_spectralcore_fft_batch_scratch_len", off, (long) offsets.length);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_fft_batch", xs, (long) n, off, (long) offsets.length, direction.code, norm.code, out, (long) n, sc, sl, det), det);
            return Ffi.doubles(out, 2L * n);
        }
    }

    /**
     * The Fourier transform of rows of unequal length. With uncertainty.
     *
     * @param x the samples (complex: re, im pairs)
     * @param stdDev one standard uncertainty for each sample, or one for all samples; complex: re, im pairs
     * @param offsets row i is the complex values offsets[i] to offsets[i + 1]
     * @param direction forward or inverse
     * @param norm the scale
     * @return the values and their variances
     * @throws SpectralException when the library rejects an input
     */
    public static ComplexU fftBatchU(double[] x, double[] stdDev, int[] offsets, Direction direction, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment off = Ffi.sizes(a, offsets);
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            int sn = Ffi.complexCount(stdDev, "stdDev");
            java.lang.foreign.MemorySegment ss = Ffi.of(a, stdDev);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * n * 8);
            java.lang.foreign.MemorySegment var = Ffi.zeros(a, 3L * n * 8);
            long sl = Ffi.size("rm_spectralcore_fft_batch_scratch_len", off, (long) offsets.length);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_fft_batch_u", xs, (long) n, ss, (long) sn, off, (long) offsets.length, direction.code, norm.code, out, (long) n, var, (long) n, sc, sl, det), det);
            return new ComplexU(Ffi.doubles(out, 2L * n), Ffi.doubles(var, 3L * n));
        }
    }

    /**
     * The sample frequencies of a transform of n values, in cycles for each unit of spacing.
     *
     * @param n the number of values
     * @param spacing the distance between samples
     * @return the n frequencies
     * @throws SpectralException when the library rejects an input
     */
    public static double[] fftfreq(int n, double spacing) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            Ffi.count(n, "n");
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) n * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_fftfreq", spacing, out, (long) n, det), det);
            return Ffi.doubles(out, n);
        }
    }

    /**
     * The sample frequencies of a real transform of n values.
     *
     * @param n the number of real samples
     * @param spacing the distance between samples
     * @return the n / 2 + 1 frequencies
     * @throws SpectralException when the library rejects an input
     */
    public static double[] rfftfreq(int n, double spacing) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            Ffi.count(n, "n");
            int m = n == 0 ? 0 : n / 2 + 1;
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) m * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_rfftfreq", (long) n, spacing, out, (long) m, det), det);
            return Ffi.doubles(out, m);
        }
    }

    /**
     * Move the zero frequency to the middle (or back). It returns a new array.
     *
     * @param x the samples (complex: re, im pairs)
     * @param shape the size of each dimension, in C order
     * @param axes the dimensions to shift
     * @return a shifted copy of x
     * @throws SpectralException when the library rejects an input
     */
    public static double[] fftshift(double[] x, int[] shape, int[] axes) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment sh = Ffi.sizes(a, shape);
            java.lang.foreign.MemorySegment ax = Ffi.sizes(a, axes);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_fftshift", xs, (long) n, sh, (long) shape.length, ax, (long) axes.length, det), det);
            return Ffi.doubles(xs, 2L * n);
        }
    }

    /**
     * The inverse of fftshift. It returns a new array.
     *
     * @param x the samples (complex: re, im pairs)
     * @param shape the size of each dimension, in C order
     * @param axes the dimensions to shift
     * @return a shifted copy of x
     * @throws SpectralException when the library rejects an input
     */
    public static double[] ifftshift(double[] x, int[] shape, int[] axes) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment sh = Ffi.sizes(a, shape);
            java.lang.foreign.MemorySegment ax = Ffi.sizes(a, axes);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_ifftshift", xs, (long) n, sh, (long) shape.length, ax, (long) axes.length, det), det);
            return Ffi.doubles(xs, 2L * n);
        }
    }

    /**
     * Amplitude and phase of a complex value with standard uncertainties (first derivative).
     *
     * @param re the real part
     * @param im the imaginary part
     * @param varRe the variance of the real part
     * @param varIm the variance of the imaginary part
     * @param covariance the covariance of both parts
     * @return the amplitude and the phase with their uncertainties
     * @throws SpectralException when the value is zero within its uncertainty
     */
    public static Polar polar(double re, double im, double varRe, double varIm, double covariance) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            java.lang.foreign.MemorySegment value = Ffi.of(a, new double[] {re, im});
            java.lang.foreign.MemorySegment variance = Ffi.of(a, new double[] {varRe, varIm, covariance});
            java.lang.foreign.MemorySegment res = Ffi.zeros(a, 4L * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_polar", value, variance, res, det), det);
            double[] r = Ffi.doubles(res, 4);
            return new Polar(r[0], r[1], r[2], r[3]);
        }
    }

    /**
     * The direct sum of the Fourier transform, for any length.
     *
     * @param x the samples (complex: re, im pairs)
     * @param direction forward or inverse
     * @param norm the scale
     * @return the transformed values (re, im pairs)
     * @throws SpectralException when the library rejects an input
     */
    public static float[] dftDirect(float[] x, Direction direction, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * n * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_dft_direct_f32", xs, (long) n, direction.code, norm.code, out, (long) n, det), det);
            return Ffi.floats(out, 2L * n);
        }
    }

    /**
     * The direct sum of the Fourier transform, for any length. With uncertainty.
     *
     * @param x the samples (complex: re, im pairs)
     * @param stdDev one standard uncertainty for each sample, or one for all samples; complex: re, im pairs
     * @param direction forward or inverse
     * @param norm the scale
     * @return the values and their variances
     * @throws SpectralException when the library rejects an input
     */
    public static ComplexUF dftDirectU(float[] x, float[] stdDev, Direction direction, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            int sn = Ffi.complexCount(stdDev, "stdDev");
            java.lang.foreign.MemorySegment ss = Ffi.of(a, stdDev);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * n * 4);
            java.lang.foreign.MemorySegment var = Ffi.zeros(a, 3L * n * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_dft_direct_u_f32", xs, (long) n, ss, (long) sn, direction.code, norm.code, out, (long) n, var, (long) n, det), det);
            return new ComplexUF(Ffi.floats(out, 2L * n), Ffi.floats(var, 3L * n));
        }
    }

    /**
     * The fast Fourier transform of complex samples, for any length.
     *
     * @param x the samples (complex: re, im pairs)
     * @param direction forward or inverse
     * @param norm the scale
     * @return the transformed values (re, im pairs)
     * @throws SpectralException when the library rejects an input
     */
    public static float[] fft(float[] x, Direction direction, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * n * 4);
            long sl = Ffi.size("rm_spectralcore_fft_scratch_len", (long) n);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_fft_f32", xs, (long) n, direction.code, norm.code, out, (long) n, sc, sl, det), det);
            return Ffi.floats(out, 2L * n);
        }
    }

    /**
     * The fast Fourier transform of complex samples, for any length. With uncertainty.
     *
     * @param x the samples (complex: re, im pairs)
     * @param stdDev one standard uncertainty for each sample, or one for all samples; complex: re, im pairs
     * @param direction forward or inverse
     * @param norm the scale
     * @return the values and their variances
     * @throws SpectralException when the library rejects an input
     */
    public static ComplexUF fftU(float[] x, float[] stdDev, Direction direction, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            int sn = Ffi.complexCount(stdDev, "stdDev");
            java.lang.foreign.MemorySegment ss = Ffi.of(a, stdDev);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * n * 4);
            java.lang.foreign.MemorySegment var = Ffi.zeros(a, 3L * n * 4);
            long sl = Ffi.size("rm_spectralcore_fft_scratch_len", (long) n);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_fft_u_f32", xs, (long) n, ss, (long) sn, direction.code, norm.code, out, (long) n, var, (long) n, sc, sl, det), det);
            return new ComplexUF(Ffi.floats(out, 2L * n), Ffi.floats(var, 3L * n));
        }
    }

    /**
     * The Fourier transform of real samples. The result has n / 2 + 1 values.
     *
     * @param x the real samples
     * @param norm the scale
     * @return the transformed values (re, im pairs)
     * @throws SpectralException when the library rejects an input
     */
    public static float[] rfft(float[] x, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = x.length;
            int m = n == 0 ? 0 : n / 2 + 1;
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * m * 4);
            long sl = Ffi.size("rm_spectralcore_fft_scratch_len", (long) n);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_rfft_f32", xs, (long) n, norm.code, out, (long) m, sc, sl, det), det);
            return Ffi.floats(out, 2L * m);
        }
    }

    /**
     * The Fourier transform of real samples. The result has n / 2 + 1 values. With uncertainty.
     *
     * @param x the real samples
     * @param stdDev one standard uncertainty for each sample, or one for all
     * @param norm the scale
     * @return the values and their variances
     * @throws SpectralException when the library rejects an input
     */
    public static ComplexUF rfftU(float[] x, float[] stdDev, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = x.length;
            int m = n == 0 ? 0 : n / 2 + 1;
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment ss = Ffi.of(a, stdDev);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * m * 4);
            java.lang.foreign.MemorySegment var = Ffi.zeros(a, 3L * m * 4);
            long sl = Ffi.size("rm_spectralcore_fft_scratch_len", (long) n);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_rfft_u_f32", xs, (long) n, ss, (long) stdDev.length, norm.code, out, (long) m, var, (long) m, sc, sl, det), det);
            return new ComplexUF(Ffi.floats(out, 2L * m), Ffi.floats(var, 3L * m));
        }
    }

    /**
     * The inverse of rfft: n real values from n / 2 + 1 complex values.
     *
     * @param x the n / 2 + 1 complex values (re, im pairs)
     * @param norm the scale
     * @param n the number of real values in the result
     * @return the real values
     * @throws SpectralException when the library rejects an input
     */
    public static float[] irfft(float[] x, Norm norm, int n) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int m = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            Ffi.count(n, "n");
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) n * 4);
            long sl = Ffi.size("rm_spectralcore_fft_scratch_len", (long) n);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_irfft_f32", xs, (long) m, norm.code, out, (long) n, sc, sl, det), det);
            return Ffi.floats(out, n);
        }
    }

    /**
     * The inverse of rfft: n real values from n / 2 + 1 complex values. With uncertainty.
     *
     * @param x the n / 2 + 1 complex values (re, im pairs)
     * @param stdDev one standard uncertainty for each sample, or one for all samples; complex: re, im pairs
     * @param norm the scale
     * @param n the number of real values in the result
     * @return the real values and their standard uncertainties
     * @throws SpectralException when the library rejects an input
     */
    public static RealUF irfftU(float[] x, float[] stdDev, Norm norm, int n) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int m = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            int sn = Ffi.complexCount(stdDev, "stdDev");
            java.lang.foreign.MemorySegment ss = Ffi.of(a, stdDev);
            Ffi.count(n, "n");
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) n * 4);
            java.lang.foreign.MemorySegment os = Ffi.zeros(a, (long) n * 4);
            long sl = Ffi.size("rm_spectralcore_fft_scratch_len", (long) n);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_irfft_u_f32", xs, (long) m, ss, (long) sn, norm.code, out, (long) n, os, (long) n, sc, sl, det), det);
            return new RealUF(Ffi.floats(out, n), Ffi.floats(os, n));
        }
    }

    /**
     * The cosine or sine transform.
     *
     * @param x the real samples
     * @param kind the cosine or sine kind
     * @param norm the scale
     * @return the real values
     * @throws SpectralException when the library rejects an input
     */
    public static float[] realTransform(float[] x, Kind kind, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = x.length;
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) n * 4);
            long sl = Ffi.size("rm_spectralcore_real_scratch_len", (long) n, kind.code);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_real_transform_f32", xs, (long) n, kind.code, norm.code, out, (long) n, sc, sl, det), det);
            return Ffi.floats(out, n);
        }
    }

    /**
     * The cosine or sine transform. With uncertainty.
     *
     * @param x the real samples
     * @param stdDev one standard uncertainty for each sample, or one for all
     * @param kind the cosine or sine kind
     * @param norm the scale
     * @return the real values and their standard uncertainties
     * @throws SpectralException when the library rejects an input
     */
    public static RealUF realTransformU(float[] x, float[] stdDev, Kind kind, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = x.length;
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment ss = Ffi.of(a, stdDev);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) n * 4);
            java.lang.foreign.MemorySegment os = Ffi.zeros(a, (long) n * 4);
            long sl = Ffi.size("rm_spectralcore_real_scratch_len", (long) n, kind.code);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_real_transform_u_f32", xs, (long) n, ss, (long) stdDev.length, kind.code, norm.code, out, (long) n, os, (long) n, sc, sl, det), det);
            return new RealUF(Ffi.floats(out, n), Ffi.floats(os, n));
        }
    }

    /**
     * The inverse cosine or sine transform.
     *
     * @param x the real samples
     * @param kind the cosine or sine kind
     * @param norm the scale
     * @return the real values
     * @throws SpectralException when the library rejects an input
     */
    public static float[] inverseRealTransform(float[] x, Kind kind, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = x.length;
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) n * 4);
            long sl = Ffi.size("rm_spectralcore_real_scratch_len", (long) n, kind.code);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_inverse_real_transform_f32", xs, (long) n, kind.code, norm.code, out, (long) n, sc, sl, det), det);
            return Ffi.floats(out, n);
        }
    }

    /**
     * The Fourier transform over some axes of an array in C order.
     *
     * @param x the samples (complex: re, im pairs)
     * @param shape the size of each dimension, in C order
     * @param axes the dimensions to transform
     * @param direction forward or inverse
     * @param norm the scale
     * @return the transformed values (re, im pairs)
     * @throws SpectralException when the library rejects an input
     */
    public static float[] fftn(float[] x, int[] shape, int[] axes, Direction direction, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment sh = Ffi.sizes(a, shape);
            java.lang.foreign.MemorySegment ax = Ffi.sizes(a, axes);
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * n * 4);
            long sl = Ffi.size("rm_spectralcore_fftn_scratch_len", sh, (long) shape.length, ax, (long) axes.length);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_fftn_f32", xs, (long) n, sh, (long) shape.length, ax, (long) axes.length, direction.code, norm.code, out, (long) n, sc, sl, det), det);
            return Ffi.floats(out, 2L * n);
        }
    }

    /**
     * The Fourier transform over some axes of an array in C order. With uncertainty.
     *
     * @param x the samples (complex: re, im pairs)
     * @param stdDev one standard uncertainty for each sample, or one for all samples; complex: re, im pairs
     * @param shape the size of each dimension, in C order
     * @param axes the dimensions to transform
     * @param direction forward or inverse
     * @param norm the scale
     * @return the values and their variances
     * @throws SpectralException when the library rejects an input
     */
    public static ComplexUF fftnU(float[] x, float[] stdDev, int[] shape, int[] axes, Direction direction, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment sh = Ffi.sizes(a, shape);
            java.lang.foreign.MemorySegment ax = Ffi.sizes(a, axes);
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            int sn = Ffi.complexCount(stdDev, "stdDev");
            java.lang.foreign.MemorySegment ss = Ffi.of(a, stdDev);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * n * 4);
            java.lang.foreign.MemorySegment var = Ffi.zeros(a, 3L * n * 4);
            long sl = Ffi.size("rm_spectralcore_fftn_scratch_len", sh, (long) shape.length, ax, (long) axes.length);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_fftn_u_f32", xs, (long) n, ss, (long) sn, sh, (long) shape.length, ax, (long) axes.length, direction.code, norm.code, out, (long) n, var, (long) n, sc, sl, det), det);
            return new ComplexUF(Ffi.floats(out, 2L * n), Ffi.floats(var, 3L * n));
        }
    }

    /**
     * A different transform on each axis of an array in C order.
     *
     * @param x the samples (complex: re, im pairs)
     * @param shape the size of each dimension, in C order
     * @param kinds what to do on each dimension
     * @param norm the scale
     * @return the transformed values (re, im pairs)
     * @throws SpectralException when the library rejects an input
     */
    public static float[] transformAxes(float[] x, int[] shape, Axis[] kinds, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment sh = Ffi.sizes(a, shape);
            java.lang.foreign.MemorySegment ks = Ffi.axisCodes(a, kinds);
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * n * 4);
            long sl = Ffi.size("rm_spectralcore_transform_axes_scratch_len", sh, (long) shape.length, ks, (long) kinds.length);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_transform_axes_f32", xs, (long) n, sh, (long) shape.length, ks, (long) kinds.length, norm.code, out, (long) n, sc, sl, det), det);
            return Ffi.floats(out, 2L * n);
        }
    }

    /**
     * A different transform on each axis of an array in C order. With uncertainty.
     *
     * @param x the samples (complex: re, im pairs)
     * @param stdDev one standard uncertainty for each sample, or one for all samples; complex: re, im pairs
     * @param shape the size of each dimension, in C order
     * @param kinds what to do on each dimension
     * @param norm the scale
     * @return the values and their variances
     * @throws SpectralException when the library rejects an input
     */
    public static ComplexUF transformAxesU(float[] x, float[] stdDev, int[] shape, Axis[] kinds, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment sh = Ffi.sizes(a, shape);
            java.lang.foreign.MemorySegment ks = Ffi.axisCodes(a, kinds);
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            int sn = Ffi.complexCount(stdDev, "stdDev");
            java.lang.foreign.MemorySegment ss = Ffi.of(a, stdDev);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * n * 4);
            java.lang.foreign.MemorySegment var = Ffi.zeros(a, 3L * n * 4);
            long sl = Ffi.size("rm_spectralcore_transform_axes_scratch_len", sh, (long) shape.length, ks, (long) kinds.length);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_transform_axes_u_f32", xs, (long) n, ss, (long) sn, sh, (long) shape.length, ks, (long) kinds.length, norm.code, out, (long) n, var, (long) n, sc, sl, det), det);
            return new ComplexUF(Ffi.floats(out, 2L * n), Ffi.floats(var, 3L * n));
        }
    }

    /**
     * The Fourier transform of rows of unequal length.
     *
     * @param x the samples (complex: re, im pairs)
     * @param offsets row i is the complex values offsets[i] to offsets[i + 1]
     * @param direction forward or inverse
     * @param norm the scale
     * @return the transformed values (re, im pairs)
     * @throws SpectralException when the library rejects an input
     */
    public static float[] fftBatch(float[] x, int[] offsets, Direction direction, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment off = Ffi.sizes(a, offsets);
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * n * 4);
            long sl = Ffi.size("rm_spectralcore_fft_batch_scratch_len", off, (long) offsets.length);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_fft_batch_f32", xs, (long) n, off, (long) offsets.length, direction.code, norm.code, out, (long) n, sc, sl, det), det);
            return Ffi.floats(out, 2L * n);
        }
    }

    /**
     * The Fourier transform of rows of unequal length. With uncertainty.
     *
     * @param x the samples (complex: re, im pairs)
     * @param stdDev one standard uncertainty for each sample, or one for all samples; complex: re, im pairs
     * @param offsets row i is the complex values offsets[i] to offsets[i + 1]
     * @param direction forward or inverse
     * @param norm the scale
     * @return the values and their variances
     * @throws SpectralException when the library rejects an input
     */
    public static ComplexUF fftBatchU(float[] x, float[] stdDev, int[] offsets, Direction direction, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment off = Ffi.sizes(a, offsets);
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            int sn = Ffi.complexCount(stdDev, "stdDev");
            java.lang.foreign.MemorySegment ss = Ffi.of(a, stdDev);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * n * 4);
            java.lang.foreign.MemorySegment var = Ffi.zeros(a, 3L * n * 4);
            long sl = Ffi.size("rm_spectralcore_fft_batch_scratch_len", off, (long) offsets.length);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_fft_batch_u_f32", xs, (long) n, ss, (long) sn, off, (long) offsets.length, direction.code, norm.code, out, (long) n, var, (long) n, sc, sl, det), det);
            return new ComplexUF(Ffi.floats(out, 2L * n), Ffi.floats(var, 3L * n));
        }
    }

    /**
     * The sample frequencies of a transform of n values, in cycles for each unit of spacing.
     *
     * @param n the number of values
     * @param spacing the distance between samples
     * @return the n frequencies
     * @throws SpectralException when the library rejects an input
     */
    public static float[] fftfreq(int n, float spacing) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            Ffi.count(n, "n");
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) n * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_fftfreq_f32", spacing, out, (long) n, det), det);
            return Ffi.floats(out, n);
        }
    }

    /**
     * The sample frequencies of a real transform of n values.
     *
     * @param n the number of real samples
     * @param spacing the distance between samples
     * @return the n / 2 + 1 frequencies
     * @throws SpectralException when the library rejects an input
     */
    public static float[] rfftfreq(int n, float spacing) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            Ffi.count(n, "n");
            int m = n == 0 ? 0 : n / 2 + 1;
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) m * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_rfftfreq_f32", (long) n, spacing, out, (long) m, det), det);
            return Ffi.floats(out, m);
        }
    }

    /**
     * Move the zero frequency to the middle (or back). It returns a new array.
     *
     * @param x the samples (complex: re, im pairs)
     * @param shape the size of each dimension, in C order
     * @param axes the dimensions to shift
     * @return a shifted copy of x
     * @throws SpectralException when the library rejects an input
     */
    public static float[] fftshift(float[] x, int[] shape, int[] axes) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment sh = Ffi.sizes(a, shape);
            java.lang.foreign.MemorySegment ax = Ffi.sizes(a, axes);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_fftshift_f32", xs, (long) n, sh, (long) shape.length, ax, (long) axes.length, det), det);
            return Ffi.floats(xs, 2L * n);
        }
    }

    /**
     * The inverse of fftshift. It returns a new array.
     *
     * @param x the samples (complex: re, im pairs)
     * @param shape the size of each dimension, in C order
     * @param axes the dimensions to shift
     * @return a shifted copy of x
     * @throws SpectralException when the library rejects an input
     */
    public static float[] ifftshift(float[] x, int[] shape, int[] axes) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = Ffi.complexCount(x, "x");
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment sh = Ffi.sizes(a, shape);
            java.lang.foreign.MemorySegment ax = Ffi.sizes(a, axes);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_ifftshift_f32", xs, (long) n, sh, (long) shape.length, ax, (long) axes.length, det), det);
            return Ffi.floats(xs, 2L * n);
        }
    }

    /**
     * Amplitude and phase of a complex value with standard uncertainties (first derivative).
     *
     * @param re the real part
     * @param im the imaginary part
     * @param varRe the variance of the real part
     * @param varIm the variance of the imaginary part
     * @param covariance the covariance of both parts
     * @return the amplitude and the phase with their uncertainties
     * @throws SpectralException when the value is zero within its uncertainty
     */
    public static PolarF polar(float re, float im, float varRe, float varIm, float covariance) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            java.lang.foreign.MemorySegment value = Ffi.of(a, new float[] {re, im});
            java.lang.foreign.MemorySegment variance = Ffi.of(a, new float[] {varRe, varIm, covariance});
            java.lang.foreign.MemorySegment res = Ffi.zeros(a, 4L * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_polar_f32", value, variance, res, det), det);
            float[] r = Ffi.floats(res, 4);
            return new PolarF(r[0], r[1], r[2], r[3]);
        }
    }

    /**
     * The next length at or above n that is a product of 2, 3 and 5.
     *
     * @param n the length
     * @return the next fast length
     * @throws SpectralException when the result does not fit
     */
    public static long nextFastLen(long n) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_next_fast_len", n, out, det), det);
            return out.get(java.lang.foreign.ValueLayout.JAVA_LONG, 0);
        }
    }

    private static int itemCount(int[] shape) {
        long p = 1;
        for (int v : shape) {
            Ffi.count(v, "shape");
            p *= v;
            if (p > Integer.MAX_VALUE) {
                throw new SpectralException(SpectralException.Kind.OVERFLOW, "shape", "has too many items");
            }
        }
        return (int) p;
    }

    private static int halfCount(int[] shape, int[] axes) {
        int n = itemCount(shape);
        if (axes.length == 0) {
            return n;
        }
        int last = axes[axes.length - 1];
        if (last < 0 || last >= shape.length || shape[last] == 0) {
            return n;
        }
        return n / shape[last] * (shape[last] / 2 + 1);
    }

    /**
     * The Fourier transform of real samples over some axes of an array in C order. The last of
     * {@code axes} is the real axis: its length n becomes n / 2 + 1.
     *
     * @param x the real samples
     * @param shape the size of each dimension, in C order
     * @param axes the dimensions to transform
     * @param norm the scale
     * @return the half spectrum (re, im pairs)
     * @throws SpectralException when the library rejects an input
     */
    public static double[] rfftn(double[] x, int[] shape, int[] axes, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = x.length;
            int m = halfCount(shape, axes);
            java.lang.foreign.MemorySegment sh = Ffi.sizes(a, shape);
            java.lang.foreign.MemorySegment ax = Ffi.sizes(a, axes);
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * m * 8);
            long sl = Ffi.size("rm_spectralcore_rfftn_scratch_len", sh, (long) shape.length, ax, (long) axes.length);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_rfftn", xs, (long) n, sh, (long) shape.length, ax, (long) axes.length, norm.code, out, (long) m, sc, sl, det), det);
            return Ffi.doubles(out, 2L * m);
        }
    }

    /**
     * The Fourier transform of real samples over some axes of an array in C order. With uncertainty.
     *
     * @param x the real samples
     * @param stdDev one standard uncertainty for each sample, or one for all samples
     * @param shape the size of each dimension, in C order
     * @param axes the dimensions to transform
     * @param norm the scale
     * @return the half spectrum and its variances
     * @throws SpectralException when the library rejects an input
     */
    public static ComplexU rfftnU(double[] x, double[] stdDev, int[] shape, int[] axes, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = x.length;
            int m = halfCount(shape, axes);
            java.lang.foreign.MemorySegment sh = Ffi.sizes(a, shape);
            java.lang.foreign.MemorySegment ax = Ffi.sizes(a, axes);
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment ss = Ffi.of(a, stdDev);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * m * 8);
            java.lang.foreign.MemorySegment var = Ffi.zeros(a, 3L * m * 8);
            long sl = Ffi.size("rm_spectralcore_rfftn_scratch_len", sh, (long) shape.length, ax, (long) axes.length);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_rfftn_u", xs, (long) n, ss, (long) stdDev.length, sh, (long) shape.length, ax, (long) axes.length, norm.code, out, (long) m, var, (long) m, sc, sl, det), det);
            return new ComplexU(Ffi.doubles(out, 2L * m), Ffi.doubles(var, 3L * m));
        }
    }

    /**
     * The inverse of rfftn. {@code shape} is the shape of the real result.
     *
     * @param x the half spectrum (re, im pairs)
     * @param shape the size of each dimension of the real result, in C order
     * @param axes the dimensions to transform
     * @param norm the scale
     * @return the real values
     * @throws SpectralException when the library rejects an input
     */
    public static double[] irfftn(double[] x, int[] shape, int[] axes, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int m = Ffi.complexCount(x, "x");
            int n = itemCount(shape);
            java.lang.foreign.MemorySegment sh = Ffi.sizes(a, shape);
            java.lang.foreign.MemorySegment ax = Ffi.sizes(a, axes);
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) n * 8);
            long sl = Ffi.size("rm_spectralcore_irfftn_scratch_len", sh, (long) shape.length, ax, (long) axes.length);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_irfftn", xs, (long) m, sh, (long) shape.length, ax, (long) axes.length, norm.code, out, (long) n, sc, sl, det), det);
            return Ffi.doubles(out, n);
        }
    }

    /**
     * The inverse of rfftn. With uncertainty.
     *
     * @param x the half spectrum (re, im pairs)
     * @param stdDev one standard uncertainty for each value, or one for all values; complex: re, im pairs
     * @param shape the size of each dimension of the real result, in C order
     * @param axes the dimensions to transform
     * @param norm the scale
     * @return the real values and their standard uncertainties
     * @throws SpectralException when the library rejects an input
     */
    public static RealU irfftnU(double[] x, double[] stdDev, int[] shape, int[] axes, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int m = Ffi.complexCount(x, "x");
            int sn = Ffi.complexCount(stdDev, "stdDev");
            int n = itemCount(shape);
            java.lang.foreign.MemorySegment sh = Ffi.sizes(a, shape);
            java.lang.foreign.MemorySegment ax = Ffi.sizes(a, axes);
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment ss = Ffi.of(a, stdDev);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) n * 8);
            java.lang.foreign.MemorySegment os = Ffi.zeros(a, (long) n * 8);
            long sl = Ffi.size("rm_spectralcore_irfftn_scratch_len", sh, (long) shape.length, ax, (long) axes.length);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_irfftn_u", xs, (long) m, ss, (long) sn, sh, (long) shape.length, ax, (long) axes.length, norm.code, out, (long) n, os, (long) n, sc, sl, det), det);
            return new RealU(Ffi.doubles(out, n), Ffi.doubles(os, n));
        }
    }

    /**
     * The discrete Hartley transform: H(k) is the sum of x(j) times cos + sin of 2 pi j k / n.
     *
     * @param x the real samples
     * @param norm the scale
     * @return the real values
     * @throws SpectralException when the library rejects an input
     */
    public static double[] hartley(double[] x, Norm norm) {
        return hartleyCall("hartley", x, norm);
    }

    /**
     * The inverse of the discrete Hartley transform.
     *
     * @param x the real values
     * @param norm the scale
     * @return the real samples
     * @throws SpectralException when the library rejects an input
     */
    public static double[] inverseHartley(double[] x, Norm norm) {
        return hartleyCall("inverse_hartley", x, norm);
    }

    private static double[] hartleyCall(String name, double[] x, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = x.length;
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) n * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_" + name + "", xs, (long) n, norm.code, out, (long) n, det), det);
            return Ffi.doubles(out, n);
        }
    }

    /**
     * The discrete Hartley transform. With uncertainty.
     *
     * @param x the real samples
     * @param stdDev one standard uncertainty for each sample, or one for all samples
     * @param norm the scale
     * @return the real values and their standard uncertainties
     * @throws SpectralException when the library rejects an input
     */
    public static RealU hartleyU(double[] x, double[] stdDev, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = x.length;
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment ss = Ffi.of(a, stdDev);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) n * 8);
            java.lang.foreign.MemorySegment os = Ffi.zeros(a, (long) n * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_hartley_u", xs, (long) n, ss, (long) stdDev.length, norm.code, out, (long) n, os, (long) n, det), det);
            return new RealU(Ffi.doubles(out, n), Ffi.doubles(os, n));
        }
    }

    /**
     * The modified discrete cosine transform: 2n samples give n coefficients.
     *
     * @param x the 2n real samples
     * @param window the 2n window values
     * @return the n coefficients
     * @throws SpectralException when the library rejects an input
     */
    public static double[] mdct(double[] x, double[] window) {
        return mdctCall("mdct", x, window, x.length / 2);
    }

    /**
     * The inverse of the modified discrete cosine transform: n coefficients give 2n windowed samples.
     *
     * @param x the n coefficients
     * @param window the 2n window values
     * @return the 2n samples, ready to overlap and add
     * @throws SpectralException when the library rejects an input
     */
    public static double[] imdct(double[] x, double[] window) {
        return mdctCall("imdct", x, window, 2 * x.length);
    }

    private static double[] mdctCall(String name, double[] x, double[] window, int outCount) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment ws = Ffi.of(a, window);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) outCount * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_" + name + "", xs, (long) x.length, ws, (long) window.length, out, (long) outCount, det), det);
            return Ffi.doubles(out, outCount);
        }
    }

    /**
     * The Walsh-Hadamard transform of a power-of-two length.
     *
     * @param x the real samples
     * @param order the row order
     * @param norm the scale
     * @return the real values
     * @throws SpectralException when the library rejects an input
     */
    public static double[] walshHadamard(double[] x, Order order, Norm norm) {
        return walshCall("walsh_hadamard", x, order, norm);
    }

    /**
     * The inverse of the Walsh-Hadamard transform.
     *
     * @param x the real values
     * @param order the row order
     * @param norm the scale
     * @return the real samples
     * @throws SpectralException when the library rejects an input
     */
    public static double[] inverseWalshHadamard(double[] x, Order order, Norm norm) {
        return walshCall("inverse_walsh_hadamard", x, order, norm);
    }

    private static double[] walshCall(String name, double[] x, Order order, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = x.length;
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) n * 8);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_" + name + "", xs, (long) n, order.code, norm.code, out, (long) n, det), det);
            return Ffi.doubles(out, n);
        }
    }

    /**
     * The Fourier transform of real samples over some axes of an array in C order. The last of
     * {@code axes} is the real axis: its length n becomes n / 2 + 1.
     *
     * @param x the real samples
     * @param shape the size of each dimension, in C order
     * @param axes the dimensions to transform
     * @param norm the scale
     * @return the half spectrum (re, im pairs)
     * @throws SpectralException when the library rejects an input
     */
    public static float[] rfftn(float[] x, int[] shape, int[] axes, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = x.length;
            int m = halfCount(shape, axes);
            java.lang.foreign.MemorySegment sh = Ffi.sizes(a, shape);
            java.lang.foreign.MemorySegment ax = Ffi.sizes(a, axes);
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * m * 4);
            long sl = Ffi.size("rm_spectralcore_rfftn_scratch_len", sh, (long) shape.length, ax, (long) axes.length);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_rfftn_f32", xs, (long) n, sh, (long) shape.length, ax, (long) axes.length, norm.code, out, (long) m, sc, sl, det), det);
            return Ffi.floats(out, 2L * m);
        }
    }

    /**
     * The Fourier transform of real samples over some axes of an array in C order. With uncertainty.
     *
     * @param x the real samples
     * @param stdDev one standard uncertainty for each sample, or one for all samples
     * @param shape the size of each dimension, in C order
     * @param axes the dimensions to transform
     * @param norm the scale
     * @return the half spectrum and its variances
     * @throws SpectralException when the library rejects an input
     */
    public static ComplexUF rfftnU(float[] x, float[] stdDev, int[] shape, int[] axes, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = x.length;
            int m = halfCount(shape, axes);
            java.lang.foreign.MemorySegment sh = Ffi.sizes(a, shape);
            java.lang.foreign.MemorySegment ax = Ffi.sizes(a, axes);
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment ss = Ffi.of(a, stdDev);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, 2L * m * 4);
            java.lang.foreign.MemorySegment var = Ffi.zeros(a, 3L * m * 4);
            long sl = Ffi.size("rm_spectralcore_rfftn_scratch_len", sh, (long) shape.length, ax, (long) axes.length);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_rfftn_u_f32", xs, (long) n, ss, (long) stdDev.length, sh, (long) shape.length, ax, (long) axes.length, norm.code, out, (long) m, var, (long) m, sc, sl, det), det);
            return new ComplexUF(Ffi.floats(out, 2L * m), Ffi.floats(var, 3L * m));
        }
    }

    /**
     * The inverse of rfftn. {@code shape} is the shape of the real result.
     *
     * @param x the half spectrum (re, im pairs)
     * @param shape the size of each dimension of the real result, in C order
     * @param axes the dimensions to transform
     * @param norm the scale
     * @return the real values
     * @throws SpectralException when the library rejects an input
     */
    public static float[] irfftn(float[] x, int[] shape, int[] axes, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int m = Ffi.complexCount(x, "x");
            int n = itemCount(shape);
            java.lang.foreign.MemorySegment sh = Ffi.sizes(a, shape);
            java.lang.foreign.MemorySegment ax = Ffi.sizes(a, axes);
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) n * 4);
            long sl = Ffi.size("rm_spectralcore_irfftn_scratch_len", sh, (long) shape.length, ax, (long) axes.length);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_irfftn_f32", xs, (long) m, sh, (long) shape.length, ax, (long) axes.length, norm.code, out, (long) n, sc, sl, det), det);
            return Ffi.floats(out, n);
        }
    }

    /**
     * The inverse of rfftn. With uncertainty.
     *
     * @param x the half spectrum (re, im pairs)
     * @param stdDev one standard uncertainty for each value, or one for all values; complex: re, im pairs
     * @param shape the size of each dimension of the real result, in C order
     * @param axes the dimensions to transform
     * @param norm the scale
     * @return the real values and their standard uncertainties
     * @throws SpectralException when the library rejects an input
     */
    public static RealUF irfftnU(float[] x, float[] stdDev, int[] shape, int[] axes, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int m = Ffi.complexCount(x, "x");
            int sn = Ffi.complexCount(stdDev, "stdDev");
            int n = itemCount(shape);
            java.lang.foreign.MemorySegment sh = Ffi.sizes(a, shape);
            java.lang.foreign.MemorySegment ax = Ffi.sizes(a, axes);
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment ss = Ffi.of(a, stdDev);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) n * 4);
            java.lang.foreign.MemorySegment os = Ffi.zeros(a, (long) n * 4);
            long sl = Ffi.size("rm_spectralcore_irfftn_scratch_len", sh, (long) shape.length, ax, (long) axes.length);
            java.lang.foreign.MemorySegment sc = Ffi.zeros(a, 2L * sl * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_irfftn_u_f32", xs, (long) m, ss, (long) sn, sh, (long) shape.length, ax, (long) axes.length, norm.code, out, (long) n, os, (long) n, sc, sl, det), det);
            return new RealUF(Ffi.floats(out, n), Ffi.floats(os, n));
        }
    }

    /**
     * The discrete Hartley transform: H(k) is the sum of x(j) times cos + sin of 2 pi j k / n.
     *
     * @param x the real samples
     * @param norm the scale
     * @return the real values
     * @throws SpectralException when the library rejects an input
     */
    public static float[] hartley(float[] x, Norm norm) {
        return hartleyCall("hartley", x, norm);
    }

    /**
     * The inverse of the discrete Hartley transform.
     *
     * @param x the real values
     * @param norm the scale
     * @return the real samples
     * @throws SpectralException when the library rejects an input
     */
    public static float[] inverseHartley(float[] x, Norm norm) {
        return hartleyCall("inverse_hartley", x, norm);
    }

    private static float[] hartleyCall(String name, float[] x, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = x.length;
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) n * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_" + name + "_f32", xs, (long) n, norm.code, out, (long) n, det), det);
            return Ffi.floats(out, n);
        }
    }

    /**
     * The discrete Hartley transform. With uncertainty.
     *
     * @param x the real samples
     * @param stdDev one standard uncertainty for each sample, or one for all samples
     * @param norm the scale
     * @return the real values and their standard uncertainties
     * @throws SpectralException when the library rejects an input
     */
    public static RealUF hartleyU(float[] x, float[] stdDev, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = x.length;
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment ss = Ffi.of(a, stdDev);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) n * 4);
            java.lang.foreign.MemorySegment os = Ffi.zeros(a, (long) n * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_hartley_u_f32", xs, (long) n, ss, (long) stdDev.length, norm.code, out, (long) n, os, (long) n, det), det);
            return new RealUF(Ffi.floats(out, n), Ffi.floats(os, n));
        }
    }

    /**
     * The modified discrete cosine transform: 2n samples give n coefficients.
     *
     * @param x the 2n real samples
     * @param window the 2n window values
     * @return the n coefficients
     * @throws SpectralException when the library rejects an input
     */
    public static float[] mdct(float[] x, float[] window) {
        return mdctCall("mdct", x, window, x.length / 2);
    }

    /**
     * The inverse of the modified discrete cosine transform: n coefficients give 2n windowed samples.
     *
     * @param x the n coefficients
     * @param window the 2n window values
     * @return the 2n samples, ready to overlap and add
     * @throws SpectralException when the library rejects an input
     */
    public static float[] imdct(float[] x, float[] window) {
        return mdctCall("imdct", x, window, 2 * x.length);
    }

    private static float[] mdctCall(String name, float[] x, float[] window, int outCount) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment ws = Ffi.of(a, window);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) outCount * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_" + name + "_f32", xs, (long) x.length, ws, (long) window.length, out, (long) outCount, det), det);
            return Ffi.floats(out, outCount);
        }
    }

    /**
     * The Walsh-Hadamard transform of a power-of-two length.
     *
     * @param x the real samples
     * @param order the row order
     * @param norm the scale
     * @return the real values
     * @throws SpectralException when the library rejects an input
     */
    public static float[] walshHadamard(float[] x, Order order, Norm norm) {
        return walshCall("walsh_hadamard", x, order, norm);
    }

    /**
     * The inverse of the Walsh-Hadamard transform.
     *
     * @param x the real values
     * @param order the row order
     * @param norm the scale
     * @return the real samples
     * @throws SpectralException when the library rejects an input
     */
    public static float[] inverseWalshHadamard(float[] x, Order order, Norm norm) {
        return walshCall("inverse_walsh_hadamard", x, order, norm);
    }

    private static float[] walshCall(String name, float[] x, Order order, Norm norm) {
        try (java.lang.foreign.Arena a = java.lang.foreign.Arena.ofConfined()) {
            int n = x.length;
            java.lang.foreign.MemorySegment xs = Ffi.of(a, x);
            java.lang.foreign.MemorySegment out = Ffi.zeros(a, (long) n * 4);
            java.lang.foreign.MemorySegment det = Ffi.detail(a);
            Ffi.check(Ffi.call("rm_spectralcore_" + name + "_f32", xs, (long) n, order.code, norm.code, out, (long) n, det), det);
            return Ffi.floats(out, n);
        }
    }
}
