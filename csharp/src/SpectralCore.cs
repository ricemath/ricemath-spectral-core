// The public API: one static method for each function of the C library, in the f64 and the f32 form.
using System.Runtime.InteropServices;

namespace RiceMath.SpectralCore;

/// <summary>The direction of a Fourier transform.</summary>
public enum Direction
{
    /// <summary>Forward transform.</summary>
    Forward = 0,

    /// <summary>Inverse transform.</summary>
    Inverse = 1,
}

/// <summary>The scale factor of a transform.</summary>
public enum Norm
{
    /// <summary>No factor forward, 1 / n inverse.</summary>
    Backward = 0,

    /// <summary>1 / sqrt(n) both ways.</summary>
    Ortho = 1,

    /// <summary>1 / n forward, no factor inverse.</summary>
    Forward = 2,
}

/// <summary>The kind of a cosine or sine transform.</summary>
public enum Kind
{
    /// <summary>Cosine transform type 1.</summary>
    Dct1 = 0,

    /// <summary>Cosine transform type 2.</summary>
    Dct2 = 1,

    /// <summary>Cosine transform type 3.</summary>
    Dct3 = 2,

    /// <summary>Cosine transform type 4.</summary>
    Dct4 = 3,

    /// <summary>Sine transform type 1.</summary>
    Dst1 = 4,

    /// <summary>Sine transform type 2.</summary>
    Dst2 = 5,

    /// <summary>Sine transform type 3.</summary>
    Dst3 = 6,

    /// <summary>Sine transform type 4.</summary>
    Dst4 = 7,
}

/// <summary>What TransformAxes does on one axis.</summary>
public enum Axis
{
    /// <summary>No transform.</summary>
    None = 0,

    /// <summary>Forward Fourier transform.</summary>
    Fft = 1,

    /// <summary>Inverse Fourier transform.</summary>
    Ifft = 2,

    /// <summary>Cosine transform type 1.</summary>
    Dct1 = 3,

    /// <summary>Cosine transform type 2.</summary>
    Dct2 = 4,

    /// <summary>Cosine transform type 3.</summary>
    Dct3 = 5,

    /// <summary>Cosine transform type 4.</summary>
    Dct4 = 6,

    /// <summary>Sine transform type 1.</summary>
    Dst1 = 7,

    /// <summary>Sine transform type 2.</summary>
    Dst2 = 8,

    /// <summary>Sine transform type 3.</summary>
    Dst3 = 9,

    /// <summary>Sine transform type 4.</summary>
    Dst4 = 10,
}

/// <summary>A complex result with its uncertainty (64-bit).</summary>
/// <param name="Value">The values as re, im pairs.</param>
/// <param name="Variance">For each value: variance of the real part, of the imaginary part, covariance.</param>
public readonly record struct ComplexU(double[] Value, double[] Variance);

/// <summary>A complex result with its uncertainty (32-bit).</summary>
/// <param name="Value">The values as re, im pairs.</param>
/// <param name="Variance">For each value: variance of the real part, of the imaginary part, covariance.</param>
public readonly record struct ComplexUF(float[] Value, float[] Variance);

/// <summary>A real result with its standard uncertainty (64-bit).</summary>
/// <param name="Value">The values.</param>
/// <param name="StdDev">The standard uncertainty of each value.</param>
public readonly record struct RealU(double[] Value, double[] StdDev);

/// <summary>A real result with its standard uncertainty (32-bit).</summary>
/// <param name="Value">The values.</param>
/// <param name="StdDev">The standard uncertainty of each value.</param>
public readonly record struct RealUF(float[] Value, float[] StdDev);

/// <summary>Amplitude and phase with standard uncertainties (64-bit).</summary>
/// <param name="Amplitude">The amplitude.</param>
/// <param name="AmplitudeStdDev">The standard uncertainty of the amplitude.</param>
/// <param name="Phase">The phase in radians.</param>
/// <param name="PhaseStdDev">The standard uncertainty of the phase.</param>
public readonly record struct PolarValue(double Amplitude, double AmplitudeStdDev, double Phase, double PhaseStdDev);

/// <summary>Amplitude and phase with standard uncertainties (32-bit).</summary>
/// <param name="Amplitude">The amplitude.</param>
/// <param name="AmplitudeStdDev">The standard uncertainty of the amplitude.</param>
/// <param name="Phase">The phase in radians.</param>
/// <param name="PhaseStdDev">The standard uncertainty of the phase.</param>
public readonly record struct PolarValueF(float Amplitude, float AmplitudeStdDev, float Phase, float PhaseStdDev);

/// <summary>The functions of the library. All methods are static and safe to call from several threads.</summary>
public static unsafe partial class SpectralCore
{
    private static int Cx<T>(ReadOnlySpan<T> v, string name)
    {
        if ((v.Length & 1) != 0)
        {
            throw new SpectralCoreException(ErrorKind.Length, name, "length must be even (re, im pairs)");
        }

        return v.Length / 2;
    }

    private static int Count(int n, string name)
    {
        if (n < 0)
        {
            throw new SpectralCoreException(ErrorKind.InvalidInput, name, "must not be negative");
        }

        return n;
    }

    private static nuint[] Sz(ReadOnlySpan<int> v, string name)
    {
        var r = new nuint[v.Length];
        for (int i = 0; i < v.Length; i++)
        {
            if (v[i] < 0)
            {
                throw new SpectralCoreException(ErrorKind.InvalidInput, name, "must not be negative");
            }

            r[i] = (nuint)v[i];
        }

        return r;
    }

    private static int[] Codes(ReadOnlySpan<Axis> v)
    {
        var r = new int[v.Length];
        for (int i = 0; i < v.Length; i++)
        {
            r[i] = (int)v[i];
        }

        return r;
    }

    private static T[] Scr<T>(nuint complexCount)
    {
        long n = 2L * (long)complexCount;
        if (n > int.MaxValue)
        {
            throw new SpectralCoreException(ErrorKind.Overflow, "scratch", "too large");
        }

        return new T[n];
    }

    private static void Check(int status, Detail* d)
    {
        if (status != 0)
        {
            throw SpectralCoreException.From(status, d);
        }
    }

    /// <summary>The next length that is a product of 2, 3 and 5 and not less than <paramref name="n"/>.</summary>
    /// <param name="n">The length.</param>
    /// <returns>The next fast length.</returns>
    /// <exception cref="SpectralCoreException">The result does not fit.</exception>
    public static long NextFastLen(long n)
    {
        if (n < 0)
        {
            throw new SpectralCoreException(ErrorKind.InvalidInput, "n", "must not be negative");
        }

        nuint result = 0;
        Detail d = default;
        Check(Native.NextFastLen((nuint)n, &result, &d), &d);
        return (long)result;
    }

    // ---- double ----

    /// <summary>The direct sum, any length. A complex array holds re, im pairs.</summary>
    /// <param name="x">Complex input.</param>
    /// <param name="direction">Forward or inverse.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Complex array of the same length.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static double[] DftDirect(ReadOnlySpan<double> x, Direction direction = Direction.Forward, Norm norm = Norm.Backward)
    {
        int n = Cx(x, "x");
        var o = new double[2 * n];
        Detail d = default;
        fixed (double* px = x, po = o)
        {
            Check(Native.DftDirect(px, (nuint)n, (int)direction, (int)norm, po, (nuint)n, &d), &d);
        }

        return o;
    }

    /// <summary>The direct sum with the output uncertainty.</summary>
    /// <param name="x">Complex input.</param>
    /// <param name="stdDev">Standard uncertainty: one complex value for each sample, or one for all.</param>
    /// <param name="direction">Forward or inverse.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Values and variances.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static ComplexU DftDirectU(ReadOnlySpan<double> x, ReadOnlySpan<double> stdDev, Direction direction = Direction.Forward, Norm norm = Norm.Backward)
    {
        int n = Cx(x, "x");
        int sn = Cx(stdDev, "stdDev");
        var o = new double[2 * n];
        var v = new double[3 * n];
        Detail d = default;
        fixed (double* px = x, ps = stdDev, po = o, pv = v)
        {
            Check(Native.DftDirectU(px, (nuint)n, ps, (nuint)sn, (int)direction, (int)norm, po, (nuint)n, pv, (nuint)n, &d), &d);
        }

        return new ComplexU(o, v);
    }

    /// <summary>The fast transform, any length.</summary>
    /// <param name="x">Complex input.</param>
    /// <param name="direction">Forward or inverse.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Complex array of the same length.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static double[] Fft(ReadOnlySpan<double> x, Direction direction = Direction.Forward, Norm norm = Norm.Backward)
    {
        int n = Cx(x, "x");
        var o = new double[2 * n];
        nuint sl = Native.FftScratchLen((nuint)n);
        var sc = Scr<double>(sl);
        Detail d = default;
        fixed (double* px = x, po = o, pc = sc)
        {
            Check(Native.Fft(px, (nuint)n, (int)direction, (int)norm, po, (nuint)n, pc, sl, &d), &d);
        }

        return o;
    }

    /// <summary>The fast transform with the output uncertainty.</summary>
    /// <param name="x">Complex input.</param>
    /// <param name="stdDev">Standard uncertainty: one complex value for each sample, or one for all.</param>
    /// <param name="direction">Forward or inverse.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Values and variances.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static ComplexU FftU(ReadOnlySpan<double> x, ReadOnlySpan<double> stdDev, Direction direction = Direction.Forward, Norm norm = Norm.Backward)
    {
        int n = Cx(x, "x");
        int sn = Cx(stdDev, "stdDev");
        var o = new double[2 * n];
        var v = new double[3 * n];
        nuint sl = Native.FftScratchLen((nuint)n);
        var sc = Scr<double>(sl);
        Detail d = default;
        fixed (double* px = x, ps = stdDev, po = o, pv = v, pc = sc)
        {
            Check(Native.FftU(px, (nuint)n, ps, (nuint)sn, (int)direction, (int)norm, po, (nuint)n, pv, (nuint)n, pc, sl, &d), &d);
        }

        return new ComplexU(o, v);
    }

    /// <summary>The transform of a real signal.</summary>
    /// <param name="x">Real input of length n.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>n / 2 + 1 complex values.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static double[] Rfft(ReadOnlySpan<double> x, Norm norm = Norm.Backward)
    {
        int n = x.Length;
        int m = n == 0 ? 0 : (n / 2) + 1;
        var o = new double[2 * m];
        nuint sl = Native.FftScratchLen((nuint)n);
        var sc = Scr<double>(sl);
        Detail d = default;
        fixed (double* px = x, po = o, pc = sc)
        {
            Check(Native.Rfft(px, (nuint)n, (int)norm, po, (nuint)m, pc, sl, &d), &d);
        }

        return o;
    }

    /// <summary>The transform of a real signal with the output uncertainty.</summary>
    /// <param name="x">Real input of length n.</param>
    /// <param name="stdDev">Standard uncertainty: one value for each sample, or one for all.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Values and variances of n / 2 + 1 complex values.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static ComplexU RfftU(ReadOnlySpan<double> x, ReadOnlySpan<double> stdDev, Norm norm = Norm.Backward)
    {
        int n = x.Length;
        int m = n == 0 ? 0 : (n / 2) + 1;
        var o = new double[2 * m];
        var v = new double[3 * m];
        nuint sl = Native.FftScratchLen((nuint)n);
        var sc = Scr<double>(sl);
        Detail d = default;
        fixed (double* px = x, ps = stdDev, po = o, pv = v, pc = sc)
        {
            Check(Native.RfftU(px, (nuint)n, ps, (nuint)stdDev.Length, (int)norm, po, (nuint)m, pv, (nuint)m, pc, sl, &d), &d);
        }

        return new ComplexU(o, v);
    }

    /// <summary>The inverse of Rfft.</summary>
    /// <param name="x">n / 2 + 1 complex values.</param>
    /// <param name="n">The length of the real result.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>n real values.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static double[] Irfft(ReadOnlySpan<double> x, int n, Norm norm = Norm.Backward)
    {
        int m = Cx(x, "x");
        Count(n, "n");
        var o = new double[n];
        nuint sl = Native.FftScratchLen((nuint)n);
        var sc = Scr<double>(sl);
        Detail d = default;
        fixed (double* px = x, po = o, pc = sc)
        {
            Check(Native.Irfft(px, (nuint)m, (int)norm, po, (nuint)n, pc, sl, &d), &d);
        }

        return o;
    }

    /// <summary>The inverse of Rfft with the output uncertainty.</summary>
    /// <param name="x">n / 2 + 1 complex values.</param>
    /// <param name="stdDev">Standard uncertainty: one complex value for each sample, or one for all.</param>
    /// <param name="n">The length of the real result.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>n real values and their standard uncertainties.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static RealU IrfftU(ReadOnlySpan<double> x, ReadOnlySpan<double> stdDev, int n, Norm norm = Norm.Backward)
    {
        int m = Cx(x, "x");
        int sn = Cx(stdDev, "stdDev");
        Count(n, "n");
        var o = new double[n];
        var os = new double[n];
        nuint sl = Native.FftScratchLen((nuint)n);
        var sc = Scr<double>(sl);
        Detail d = default;
        fixed (double* px = x, ps = stdDev, po = o, pq = os, pc = sc)
        {
            Check(Native.IrfftU(px, (nuint)m, ps, (nuint)sn, (int)norm, po, (nuint)n, pq, (nuint)n, pc, sl, &d), &d);
        }

        return new RealU(o, os);
    }

    /// <summary>A cosine or sine transform (the unnormalised form of scipy.fft).</summary>
    /// <param name="x">Real input.</param>
    /// <param name="kind">The kind.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Real array of the same length.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static double[] RealTransform(ReadOnlySpan<double> x, Kind kind, Norm norm = Norm.Backward)
    {
        int n = x.Length;
        var o = new double[n];
        nuint sl = Native.RealScratchLen((nuint)n, (int)kind);
        var sc = Scr<double>(sl);
        Detail d = default;
        fixed (double* px = x, po = o, pc = sc)
        {
            Check(Native.RealTransform(px, (nuint)n, (int)kind, (int)norm, po, (nuint)n, pc, sl, &d), &d);
        }

        return o;
    }

    /// <summary>A cosine or sine transform with the output uncertainty.</summary>
    /// <param name="x">Real input.</param>
    /// <param name="stdDev">Standard uncertainty: one value for each sample, or one for all.</param>
    /// <param name="kind">The kind.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Values and standard uncertainties.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static RealU RealTransformU(ReadOnlySpan<double> x, ReadOnlySpan<double> stdDev, Kind kind, Norm norm = Norm.Backward)
    {
        int n = x.Length;
        var o = new double[n];
        var os = new double[n];
        nuint sl = Native.RealScratchLen((nuint)n, (int)kind);
        var sc = Scr<double>(sl);
        Detail d = default;
        fixed (double* px = x, ps = stdDev, po = o, pq = os, pc = sc)
        {
            Check(Native.RealTransformU(px, (nuint)n, ps, (nuint)stdDev.Length, (int)kind, (int)norm, po, (nuint)n, pq, (nuint)n, pc, sl, &d), &d);
        }

        return new RealU(o, os);
    }

    /// <summary>The inverse cosine or sine transform.</summary>
    /// <param name="x">Real input.</param>
    /// <param name="kind">The kind of the forward transform.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Real array of the same length.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static double[] InverseRealTransform(ReadOnlySpan<double> x, Kind kind, Norm norm = Norm.Backward)
    {
        int n = x.Length;
        var o = new double[n];
        nuint sl = Native.RealScratchLen((nuint)n, (int)kind);
        var sc = Scr<double>(sl);
        Detail d = default;
        fixed (double* px = x, po = o, pc = sc)
        {
            Check(Native.InverseRealTransform(px, (nuint)n, (int)kind, (int)norm, po, (nuint)n, pc, sl, &d), &d);
        }

        return o;
    }

    /// <summary>A Fourier transform over some axes of an array in C order.</summary>
    /// <param name="x">Complex input.</param>
    /// <param name="shape">The shape.</param>
    /// <param name="axes">The axes to transform.</param>
    /// <param name="direction">Forward or inverse.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Complex array of the same shape.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static double[] Fftn(ReadOnlySpan<double> x, ReadOnlySpan<int> shape, ReadOnlySpan<int> axes, Direction direction = Direction.Forward, Norm norm = Norm.Backward)
    {
        int n = Cx(x, "x");
        nuint[] sh = Sz(shape, "shape");
        nuint[] ax = Sz(axes, "axes");
        var o = new double[2 * n];
        Detail d = default;
        fixed (nuint* psh = sh, pax = ax)
        {
            nuint sl = Native.FftnScratchLen(psh, (nuint)sh.Length, pax, (nuint)ax.Length);
            var sc = Scr<double>(sl);
            fixed (double* px = x, po = o, pc = sc)
            {
                Check(Native.Fftn(px, (nuint)n, psh, (nuint)sh.Length, pax, (nuint)ax.Length, (int)direction, (int)norm, po, (nuint)n, pc, sl, &d), &d);
            }
        }

        return o;
    }

    /// <summary>A Fourier transform over some axes with the output uncertainty.</summary>
    /// <param name="x">Complex input.</param>
    /// <param name="stdDev">Standard uncertainty: one complex value for each sample, or one for all.</param>
    /// <param name="shape">The shape.</param>
    /// <param name="axes">The axes to transform.</param>
    /// <param name="direction">Forward or inverse.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Values and variances.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static ComplexU FftnU(ReadOnlySpan<double> x, ReadOnlySpan<double> stdDev, ReadOnlySpan<int> shape, ReadOnlySpan<int> axes, Direction direction = Direction.Forward, Norm norm = Norm.Backward)
    {
        int n = Cx(x, "x");
        int sn = Cx(stdDev, "stdDev");
        nuint[] sh = Sz(shape, "shape");
        nuint[] ax = Sz(axes, "axes");
        var o = new double[2 * n];
        var v = new double[3 * n];
        Detail d = default;
        fixed (nuint* psh = sh, pax = ax)
        {
            nuint sl = Native.FftnScratchLen(psh, (nuint)sh.Length, pax, (nuint)ax.Length);
            var sc = Scr<double>(sl);
            fixed (double* px = x, ps = stdDev, po = o, pv = v, pc = sc)
            {
                Check(Native.FftnU(px, (nuint)n, ps, (nuint)sn, psh, (nuint)sh.Length, pax, (nuint)ax.Length, (int)direction, (int)norm, po, (nuint)n, pv, (nuint)n, pc, sl, &d), &d);
            }
        }

        return new ComplexU(o, v);
    }

    /// <summary>A different transform on each axis of an array in C order.</summary>
    /// <param name="x">Complex input.</param>
    /// <param name="shape">The shape.</param>
    /// <param name="kinds">What to do on each axis.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Complex array of the same shape.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static double[] TransformAxes(ReadOnlySpan<double> x, ReadOnlySpan<int> shape, ReadOnlySpan<Axis> kinds, Norm norm = Norm.Backward)
    {
        int n = Cx(x, "x");
        nuint[] sh = Sz(shape, "shape");
        int[] ks = Codes(kinds);
        var o = new double[2 * n];
        Detail d = default;
        fixed (nuint* psh = sh)
        fixed (int* pk = ks)
        {
            nuint sl = Native.TransformAxesScratchLen(psh, (nuint)sh.Length, pk, (nuint)ks.Length);
            var sc = Scr<double>(sl);
            fixed (double* px = x, po = o, pc = sc)
            {
                Check(Native.TransformAxes(px, (nuint)n, psh, (nuint)sh.Length, pk, (nuint)ks.Length, (int)norm, po, (nuint)n, pc, sl, &d), &d);
            }
        }

        return o;
    }

    /// <summary>A different transform on each axis with the output uncertainty.</summary>
    /// <param name="x">Complex input.</param>
    /// <param name="stdDev">Standard uncertainty: one complex value for each sample, or one for all.</param>
    /// <param name="shape">The shape.</param>
    /// <param name="kinds">What to do on each axis.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Values and variances.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static ComplexU TransformAxesU(ReadOnlySpan<double> x, ReadOnlySpan<double> stdDev, ReadOnlySpan<int> shape, ReadOnlySpan<Axis> kinds, Norm norm = Norm.Backward)
    {
        int n = Cx(x, "x");
        int sn = Cx(stdDev, "stdDev");
        nuint[] sh = Sz(shape, "shape");
        int[] ks = Codes(kinds);
        var o = new double[2 * n];
        var v = new double[3 * n];
        Detail d = default;
        fixed (nuint* psh = sh)
        fixed (int* pk = ks)
        {
            nuint sl = Native.TransformAxesScratchLen(psh, (nuint)sh.Length, pk, (nuint)ks.Length);
            var sc = Scr<double>(sl);
            fixed (double* px = x, ps = stdDev, po = o, pv = v, pc = sc)
            {
                Check(Native.TransformAxesU(px, (nuint)n, ps, (nuint)sn, psh, (nuint)sh.Length, pk, (nuint)ks.Length, (int)norm, po, (nuint)n, pv, (nuint)n, pc, sl, &d), &d);
            }
        }

        return new ComplexU(o, v);
    }

    /// <summary>Fourier transforms of rows of unequal length.</summary>
    /// <param name="x">Complex input, all rows one after the other.</param>
    /// <param name="offsets">Row i is the complex values offsets[i] to offsets[i + 1].</param>
    /// <param name="direction">Forward or inverse.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Complex array of the same length.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static double[] FftBatch(ReadOnlySpan<double> x, ReadOnlySpan<int> offsets, Direction direction = Direction.Forward, Norm norm = Norm.Backward)
    {
        int n = Cx(x, "x");
        nuint[] off = Sz(offsets, "offsets");
        var o = new double[2 * n];
        Detail d = default;
        fixed (nuint* po2 = off)
        {
            nuint sl = Native.FftBatchScratchLen(po2, (nuint)off.Length);
            var sc = Scr<double>(sl);
            fixed (double* px = x, po = o, pc = sc)
            {
                Check(Native.FftBatch(px, (nuint)n, po2, (nuint)off.Length, (int)direction, (int)norm, po, (nuint)n, pc, sl, &d), &d);
            }
        }

        return o;
    }

    /// <summary>Fourier transforms of rows of unequal length with the output uncertainty.</summary>
    /// <param name="x">Complex input, all rows one after the other.</param>
    /// <param name="stdDev">Standard uncertainty: one complex value for each sample, or one for all.</param>
    /// <param name="offsets">Row i is the complex values offsets[i] to offsets[i + 1].</param>
    /// <param name="direction">Forward or inverse.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Values and variances.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static ComplexU FftBatchU(ReadOnlySpan<double> x, ReadOnlySpan<double> stdDev, ReadOnlySpan<int> offsets, Direction direction = Direction.Forward, Norm norm = Norm.Backward)
    {
        int n = Cx(x, "x");
        int sn = Cx(stdDev, "stdDev");
        nuint[] off = Sz(offsets, "offsets");
        var o = new double[2 * n];
        var v = new double[3 * n];
        Detail d = default;
        fixed (nuint* po2 = off)
        {
            nuint sl = Native.FftBatchScratchLen(po2, (nuint)off.Length);
            var sc = Scr<double>(sl);
            fixed (double* px = x, ps = stdDev, po = o, pv = v, pc = sc)
            {
                Check(Native.FftBatchU(px, (nuint)n, ps, (nuint)sn, po2, (nuint)off.Length, (int)direction, (int)norm, po, (nuint)n, pv, (nuint)n, pc, sl, &d), &d);
            }
        }

        return new ComplexU(o, v);
    }

    /// <summary>The frequencies of a transform of length n.</summary>
    /// <param name="n">The length.</param>
    /// <param name="spacing">The sample spacing.</param>
    /// <returns>n frequencies in 1 / (unit of spacing).</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static double[] FftFreq(int n, double spacing)
    {
        Count(n, "n");
        var o = new double[n];
        Detail d = default;
        fixed (double* po = o)
        {
            Check(Native.Fftfreq(spacing, po, (nuint)n, &d), &d);
        }

        return o;
    }

    /// <summary>The frequencies of Rfft for length n.</summary>
    /// <param name="n">The length of the real signal.</param>
    /// <param name="spacing">The sample spacing.</param>
    /// <returns>n / 2 + 1 frequencies.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static double[] RfftFreq(int n, double spacing)
    {
        Count(n, "n");
        int m = n == 0 ? 0 : (n / 2) + 1;
        var o = new double[m];
        Detail d = default;
        fixed (double* po = o)
        {
            Check(Native.Rfftfreq((nuint)n, spacing, po, (nuint)m, &d), &d);
        }

        return o;
    }

    /// <summary>Move the zero frequency to the centre.</summary>
    /// <param name="x">Complex input.</param>
    /// <param name="shape">The shape.</param>
    /// <param name="axes">The axes to shift.</param>
    /// <returns>A shifted copy of x.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static double[] FftShift(ReadOnlySpan<double> x, ReadOnlySpan<int> shape, ReadOnlySpan<int> axes)
    {
        int n = Cx(x, "x");
        nuint[] sh = Sz(shape, "shape");
        nuint[] ax = Sz(axes, "axes");
        double[] o = x.ToArray();
        Detail d = default;
        fixed (double* po = o)
        fixed (nuint* psh = sh, pax = ax)
        {
            Check(Native.Fftshift(po, (nuint)n, psh, (nuint)sh.Length, pax, (nuint)ax.Length, &d), &d);
        }

        return o;
    }

    /// <summary>The inverse of FftShift.</summary>
    /// <param name="x">Complex input.</param>
    /// <param name="shape">The shape.</param>
    /// <param name="axes">The axes to shift.</param>
    /// <returns>A shifted copy of x.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static double[] IfftShift(ReadOnlySpan<double> x, ReadOnlySpan<int> shape, ReadOnlySpan<int> axes)
    {
        int n = Cx(x, "x");
        nuint[] sh = Sz(shape, "shape");
        nuint[] ax = Sz(axes, "axes");
        double[] o = x.ToArray();
        Detail d = default;
        fixed (double* po = o)
        fixed (nuint* psh = sh, pax = ax)
        {
            Check(Native.Ifftshift(po, (nuint)n, psh, (nuint)sh.Length, pax, (nuint)ax.Length, &d), &d);
        }

        return o;
    }

    /// <summary>Amplitude and phase of a complex value, by the first derivative.</summary>
    /// <param name="re">Real part.</param>
    /// <param name="im">Imaginary part.</param>
    /// <param name="varRe">Variance of the real part.</param>
    /// <param name="varIm">Variance of the imaginary part.</param>
    /// <param name="covariance">Covariance of the two parts.</param>
    /// <returns>Amplitude and phase (radians) with standard uncertainties.</returns>
    /// <exception cref="SpectralCoreException">The value is zero within its uncertainty.</exception>
    public static PolarValue Polar(double re, double im, double varRe, double varIm, double covariance)
    {
        double* r = stackalloc double[4];
        Detail d = default;
        var value = new C64 { Re = re, Im = im };
        var variance = new Variance64 { Re = varRe, Im = varIm, Covariance = covariance };
        Check(Native.Polar(value, variance, r, &d), &d);
        return new PolarValue(r[0], r[1], r[2], r[3]);
    }


    // ---- float ----

    /// <summary>The direct sum, any length. A complex array holds re, im pairs.</summary>
    /// <param name="x">Complex input.</param>
    /// <param name="direction">Forward or inverse.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Complex array of the same length.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static float[] DftDirect(ReadOnlySpan<float> x, Direction direction = Direction.Forward, Norm norm = Norm.Backward)
    {
        int n = Cx(x, "x");
        var o = new float[2 * n];
        Detail d = default;
        fixed (float* px = x, po = o)
        {
            Check(Native.DftDirectF32(px, (nuint)n, (int)direction, (int)norm, po, (nuint)n, &d), &d);
        }

        return o;
    }

    /// <summary>The direct sum with the output uncertainty.</summary>
    /// <param name="x">Complex input.</param>
    /// <param name="stdDev">Standard uncertainty: one complex value for each sample, or one for all.</param>
    /// <param name="direction">Forward or inverse.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Values and variances.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static ComplexUF DftDirectU(ReadOnlySpan<float> x, ReadOnlySpan<float> stdDev, Direction direction = Direction.Forward, Norm norm = Norm.Backward)
    {
        int n = Cx(x, "x");
        int sn = Cx(stdDev, "stdDev");
        var o = new float[2 * n];
        var v = new float[3 * n];
        Detail d = default;
        fixed (float* px = x, ps = stdDev, po = o, pv = v)
        {
            Check(Native.DftDirectUF32(px, (nuint)n, ps, (nuint)sn, (int)direction, (int)norm, po, (nuint)n, pv, (nuint)n, &d), &d);
        }

        return new ComplexUF(o, v);
    }

    /// <summary>The fast transform, any length.</summary>
    /// <param name="x">Complex input.</param>
    /// <param name="direction">Forward or inverse.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Complex array of the same length.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static float[] Fft(ReadOnlySpan<float> x, Direction direction = Direction.Forward, Norm norm = Norm.Backward)
    {
        int n = Cx(x, "x");
        var o = new float[2 * n];
        nuint sl = Native.FftScratchLen((nuint)n);
        var sc = Scr<float>(sl);
        Detail d = default;
        fixed (float* px = x, po = o, pc = sc)
        {
            Check(Native.FftF32(px, (nuint)n, (int)direction, (int)norm, po, (nuint)n, pc, sl, &d), &d);
        }

        return o;
    }

    /// <summary>The fast transform with the output uncertainty.</summary>
    /// <param name="x">Complex input.</param>
    /// <param name="stdDev">Standard uncertainty: one complex value for each sample, or one for all.</param>
    /// <param name="direction">Forward or inverse.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Values and variances.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static ComplexUF FftU(ReadOnlySpan<float> x, ReadOnlySpan<float> stdDev, Direction direction = Direction.Forward, Norm norm = Norm.Backward)
    {
        int n = Cx(x, "x");
        int sn = Cx(stdDev, "stdDev");
        var o = new float[2 * n];
        var v = new float[3 * n];
        nuint sl = Native.FftScratchLen((nuint)n);
        var sc = Scr<float>(sl);
        Detail d = default;
        fixed (float* px = x, ps = stdDev, po = o, pv = v, pc = sc)
        {
            Check(Native.FftUF32(px, (nuint)n, ps, (nuint)sn, (int)direction, (int)norm, po, (nuint)n, pv, (nuint)n, pc, sl, &d), &d);
        }

        return new ComplexUF(o, v);
    }

    /// <summary>The transform of a real signal.</summary>
    /// <param name="x">Real input of length n.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>n / 2 + 1 complex values.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static float[] Rfft(ReadOnlySpan<float> x, Norm norm = Norm.Backward)
    {
        int n = x.Length;
        int m = n == 0 ? 0 : (n / 2) + 1;
        var o = new float[2 * m];
        nuint sl = Native.FftScratchLen((nuint)n);
        var sc = Scr<float>(sl);
        Detail d = default;
        fixed (float* px = x, po = o, pc = sc)
        {
            Check(Native.RfftF32(px, (nuint)n, (int)norm, po, (nuint)m, pc, sl, &d), &d);
        }

        return o;
    }

    /// <summary>The transform of a real signal with the output uncertainty.</summary>
    /// <param name="x">Real input of length n.</param>
    /// <param name="stdDev">Standard uncertainty: one value for each sample, or one for all.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Values and variances of n / 2 + 1 complex values.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static ComplexUF RfftU(ReadOnlySpan<float> x, ReadOnlySpan<float> stdDev, Norm norm = Norm.Backward)
    {
        int n = x.Length;
        int m = n == 0 ? 0 : (n / 2) + 1;
        var o = new float[2 * m];
        var v = new float[3 * m];
        nuint sl = Native.FftScratchLen((nuint)n);
        var sc = Scr<float>(sl);
        Detail d = default;
        fixed (float* px = x, ps = stdDev, po = o, pv = v, pc = sc)
        {
            Check(Native.RfftUF32(px, (nuint)n, ps, (nuint)stdDev.Length, (int)norm, po, (nuint)m, pv, (nuint)m, pc, sl, &d), &d);
        }

        return new ComplexUF(o, v);
    }

    /// <summary>The inverse of Rfft.</summary>
    /// <param name="x">n / 2 + 1 complex values.</param>
    /// <param name="n">The length of the real result.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>n real values.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static float[] Irfft(ReadOnlySpan<float> x, int n, Norm norm = Norm.Backward)
    {
        int m = Cx(x, "x");
        Count(n, "n");
        var o = new float[n];
        nuint sl = Native.FftScratchLen((nuint)n);
        var sc = Scr<float>(sl);
        Detail d = default;
        fixed (float* px = x, po = o, pc = sc)
        {
            Check(Native.IrfftF32(px, (nuint)m, (int)norm, po, (nuint)n, pc, sl, &d), &d);
        }

        return o;
    }

    /// <summary>The inverse of Rfft with the output uncertainty.</summary>
    /// <param name="x">n / 2 + 1 complex values.</param>
    /// <param name="stdDev">Standard uncertainty: one complex value for each sample, or one for all.</param>
    /// <param name="n">The length of the real result.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>n real values and their standard uncertainties.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static RealUF IrfftU(ReadOnlySpan<float> x, ReadOnlySpan<float> stdDev, int n, Norm norm = Norm.Backward)
    {
        int m = Cx(x, "x");
        int sn = Cx(stdDev, "stdDev");
        Count(n, "n");
        var o = new float[n];
        var os = new float[n];
        nuint sl = Native.FftScratchLen((nuint)n);
        var sc = Scr<float>(sl);
        Detail d = default;
        fixed (float* px = x, ps = stdDev, po = o, pq = os, pc = sc)
        {
            Check(Native.IrfftUF32(px, (nuint)m, ps, (nuint)sn, (int)norm, po, (nuint)n, pq, (nuint)n, pc, sl, &d), &d);
        }

        return new RealUF(o, os);
    }

    /// <summary>A cosine or sine transform (the unnormalised form of scipy.fft).</summary>
    /// <param name="x">Real input.</param>
    /// <param name="kind">The kind.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Real array of the same length.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static float[] RealTransform(ReadOnlySpan<float> x, Kind kind, Norm norm = Norm.Backward)
    {
        int n = x.Length;
        var o = new float[n];
        nuint sl = Native.RealScratchLen((nuint)n, (int)kind);
        var sc = Scr<float>(sl);
        Detail d = default;
        fixed (float* px = x, po = o, pc = sc)
        {
            Check(Native.RealTransformF32(px, (nuint)n, (int)kind, (int)norm, po, (nuint)n, pc, sl, &d), &d);
        }

        return o;
    }

    /// <summary>A cosine or sine transform with the output uncertainty.</summary>
    /// <param name="x">Real input.</param>
    /// <param name="stdDev">Standard uncertainty: one value for each sample, or one for all.</param>
    /// <param name="kind">The kind.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Values and standard uncertainties.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static RealUF RealTransformU(ReadOnlySpan<float> x, ReadOnlySpan<float> stdDev, Kind kind, Norm norm = Norm.Backward)
    {
        int n = x.Length;
        var o = new float[n];
        var os = new float[n];
        nuint sl = Native.RealScratchLen((nuint)n, (int)kind);
        var sc = Scr<float>(sl);
        Detail d = default;
        fixed (float* px = x, ps = stdDev, po = o, pq = os, pc = sc)
        {
            Check(Native.RealTransformUF32(px, (nuint)n, ps, (nuint)stdDev.Length, (int)kind, (int)norm, po, (nuint)n, pq, (nuint)n, pc, sl, &d), &d);
        }

        return new RealUF(o, os);
    }

    /// <summary>The inverse cosine or sine transform.</summary>
    /// <param name="x">Real input.</param>
    /// <param name="kind">The kind of the forward transform.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Real array of the same length.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static float[] InverseRealTransform(ReadOnlySpan<float> x, Kind kind, Norm norm = Norm.Backward)
    {
        int n = x.Length;
        var o = new float[n];
        nuint sl = Native.RealScratchLen((nuint)n, (int)kind);
        var sc = Scr<float>(sl);
        Detail d = default;
        fixed (float* px = x, po = o, pc = sc)
        {
            Check(Native.InverseRealTransformF32(px, (nuint)n, (int)kind, (int)norm, po, (nuint)n, pc, sl, &d), &d);
        }

        return o;
    }

    /// <summary>A Fourier transform over some axes of an array in C order.</summary>
    /// <param name="x">Complex input.</param>
    /// <param name="shape">The shape.</param>
    /// <param name="axes">The axes to transform.</param>
    /// <param name="direction">Forward or inverse.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Complex array of the same shape.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static float[] Fftn(ReadOnlySpan<float> x, ReadOnlySpan<int> shape, ReadOnlySpan<int> axes, Direction direction = Direction.Forward, Norm norm = Norm.Backward)
    {
        int n = Cx(x, "x");
        nuint[] sh = Sz(shape, "shape");
        nuint[] ax = Sz(axes, "axes");
        var o = new float[2 * n];
        Detail d = default;
        fixed (nuint* psh = sh, pax = ax)
        {
            nuint sl = Native.FftnScratchLen(psh, (nuint)sh.Length, pax, (nuint)ax.Length);
            var sc = Scr<float>(sl);
            fixed (float* px = x, po = o, pc = sc)
            {
                Check(Native.FftnF32(px, (nuint)n, psh, (nuint)sh.Length, pax, (nuint)ax.Length, (int)direction, (int)norm, po, (nuint)n, pc, sl, &d), &d);
            }
        }

        return o;
    }

    /// <summary>A Fourier transform over some axes with the output uncertainty.</summary>
    /// <param name="x">Complex input.</param>
    /// <param name="stdDev">Standard uncertainty: one complex value for each sample, or one for all.</param>
    /// <param name="shape">The shape.</param>
    /// <param name="axes">The axes to transform.</param>
    /// <param name="direction">Forward or inverse.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Values and variances.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static ComplexUF FftnU(ReadOnlySpan<float> x, ReadOnlySpan<float> stdDev, ReadOnlySpan<int> shape, ReadOnlySpan<int> axes, Direction direction = Direction.Forward, Norm norm = Norm.Backward)
    {
        int n = Cx(x, "x");
        int sn = Cx(stdDev, "stdDev");
        nuint[] sh = Sz(shape, "shape");
        nuint[] ax = Sz(axes, "axes");
        var o = new float[2 * n];
        var v = new float[3 * n];
        Detail d = default;
        fixed (nuint* psh = sh, pax = ax)
        {
            nuint sl = Native.FftnScratchLen(psh, (nuint)sh.Length, pax, (nuint)ax.Length);
            var sc = Scr<float>(sl);
            fixed (float* px = x, ps = stdDev, po = o, pv = v, pc = sc)
            {
                Check(Native.FftnUF32(px, (nuint)n, ps, (nuint)sn, psh, (nuint)sh.Length, pax, (nuint)ax.Length, (int)direction, (int)norm, po, (nuint)n, pv, (nuint)n, pc, sl, &d), &d);
            }
        }

        return new ComplexUF(o, v);
    }

    /// <summary>A different transform on each axis of an array in C order.</summary>
    /// <param name="x">Complex input.</param>
    /// <param name="shape">The shape.</param>
    /// <param name="kinds">What to do on each axis.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Complex array of the same shape.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static float[] TransformAxes(ReadOnlySpan<float> x, ReadOnlySpan<int> shape, ReadOnlySpan<Axis> kinds, Norm norm = Norm.Backward)
    {
        int n = Cx(x, "x");
        nuint[] sh = Sz(shape, "shape");
        int[] ks = Codes(kinds);
        var o = new float[2 * n];
        Detail d = default;
        fixed (nuint* psh = sh)
        fixed (int* pk = ks)
        {
            nuint sl = Native.TransformAxesScratchLen(psh, (nuint)sh.Length, pk, (nuint)ks.Length);
            var sc = Scr<float>(sl);
            fixed (float* px = x, po = o, pc = sc)
            {
                Check(Native.TransformAxesF32(px, (nuint)n, psh, (nuint)sh.Length, pk, (nuint)ks.Length, (int)norm, po, (nuint)n, pc, sl, &d), &d);
            }
        }

        return o;
    }

    /// <summary>A different transform on each axis with the output uncertainty.</summary>
    /// <param name="x">Complex input.</param>
    /// <param name="stdDev">Standard uncertainty: one complex value for each sample, or one for all.</param>
    /// <param name="shape">The shape.</param>
    /// <param name="kinds">What to do on each axis.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Values and variances.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static ComplexUF TransformAxesU(ReadOnlySpan<float> x, ReadOnlySpan<float> stdDev, ReadOnlySpan<int> shape, ReadOnlySpan<Axis> kinds, Norm norm = Norm.Backward)
    {
        int n = Cx(x, "x");
        int sn = Cx(stdDev, "stdDev");
        nuint[] sh = Sz(shape, "shape");
        int[] ks = Codes(kinds);
        var o = new float[2 * n];
        var v = new float[3 * n];
        Detail d = default;
        fixed (nuint* psh = sh)
        fixed (int* pk = ks)
        {
            nuint sl = Native.TransformAxesScratchLen(psh, (nuint)sh.Length, pk, (nuint)ks.Length);
            var sc = Scr<float>(sl);
            fixed (float* px = x, ps = stdDev, po = o, pv = v, pc = sc)
            {
                Check(Native.TransformAxesUF32(px, (nuint)n, ps, (nuint)sn, psh, (nuint)sh.Length, pk, (nuint)ks.Length, (int)norm, po, (nuint)n, pv, (nuint)n, pc, sl, &d), &d);
            }
        }

        return new ComplexUF(o, v);
    }

    /// <summary>Fourier transforms of rows of unequal length.</summary>
    /// <param name="x">Complex input, all rows one after the other.</param>
    /// <param name="offsets">Row i is the complex values offsets[i] to offsets[i + 1].</param>
    /// <param name="direction">Forward or inverse.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Complex array of the same length.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static float[] FftBatch(ReadOnlySpan<float> x, ReadOnlySpan<int> offsets, Direction direction = Direction.Forward, Norm norm = Norm.Backward)
    {
        int n = Cx(x, "x");
        nuint[] off = Sz(offsets, "offsets");
        var o = new float[2 * n];
        Detail d = default;
        fixed (nuint* po2 = off)
        {
            nuint sl = Native.FftBatchScratchLen(po2, (nuint)off.Length);
            var sc = Scr<float>(sl);
            fixed (float* px = x, po = o, pc = sc)
            {
                Check(Native.FftBatchF32(px, (nuint)n, po2, (nuint)off.Length, (int)direction, (int)norm, po, (nuint)n, pc, sl, &d), &d);
            }
        }

        return o;
    }

    /// <summary>Fourier transforms of rows of unequal length with the output uncertainty.</summary>
    /// <param name="x">Complex input, all rows one after the other.</param>
    /// <param name="stdDev">Standard uncertainty: one complex value for each sample, or one for all.</param>
    /// <param name="offsets">Row i is the complex values offsets[i] to offsets[i + 1].</param>
    /// <param name="direction">Forward or inverse.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Values and variances.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static ComplexUF FftBatchU(ReadOnlySpan<float> x, ReadOnlySpan<float> stdDev, ReadOnlySpan<int> offsets, Direction direction = Direction.Forward, Norm norm = Norm.Backward)
    {
        int n = Cx(x, "x");
        int sn = Cx(stdDev, "stdDev");
        nuint[] off = Sz(offsets, "offsets");
        var o = new float[2 * n];
        var v = new float[3 * n];
        Detail d = default;
        fixed (nuint* po2 = off)
        {
            nuint sl = Native.FftBatchScratchLen(po2, (nuint)off.Length);
            var sc = Scr<float>(sl);
            fixed (float* px = x, ps = stdDev, po = o, pv = v, pc = sc)
            {
                Check(Native.FftBatchUF32(px, (nuint)n, ps, (nuint)sn, po2, (nuint)off.Length, (int)direction, (int)norm, po, (nuint)n, pv, (nuint)n, pc, sl, &d), &d);
            }
        }

        return new ComplexUF(o, v);
    }

    /// <summary>The frequencies of a transform of length n.</summary>
    /// <param name="n">The length.</param>
    /// <param name="spacing">The sample spacing.</param>
    /// <returns>n frequencies in 1 / (unit of spacing).</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static float[] FftFreq(int n, float spacing)
    {
        Count(n, "n");
        var o = new float[n];
        Detail d = default;
        fixed (float* po = o)
        {
            Check(Native.FftfreqF32(spacing, po, (nuint)n, &d), &d);
        }

        return o;
    }

    /// <summary>The frequencies of Rfft for length n.</summary>
    /// <param name="n">The length of the real signal.</param>
    /// <param name="spacing">The sample spacing.</param>
    /// <returns>n / 2 + 1 frequencies.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static float[] RfftFreq(int n, float spacing)
    {
        Count(n, "n");
        int m = n == 0 ? 0 : (n / 2) + 1;
        var o = new float[m];
        Detail d = default;
        fixed (float* po = o)
        {
            Check(Native.RfftfreqF32((nuint)n, spacing, po, (nuint)m, &d), &d);
        }

        return o;
    }

    /// <summary>Move the zero frequency to the centre.</summary>
    /// <param name="x">Complex input.</param>
    /// <param name="shape">The shape.</param>
    /// <param name="axes">The axes to shift.</param>
    /// <returns>A shifted copy of x.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static float[] FftShift(ReadOnlySpan<float> x, ReadOnlySpan<int> shape, ReadOnlySpan<int> axes)
    {
        int n = Cx(x, "x");
        nuint[] sh = Sz(shape, "shape");
        nuint[] ax = Sz(axes, "axes");
        float[] o = x.ToArray();
        Detail d = default;
        fixed (float* po = o)
        fixed (nuint* psh = sh, pax = ax)
        {
            Check(Native.FftshiftF32(po, (nuint)n, psh, (nuint)sh.Length, pax, (nuint)ax.Length, &d), &d);
        }

        return o;
    }

    /// <summary>The inverse of FftShift.</summary>
    /// <param name="x">Complex input.</param>
    /// <param name="shape">The shape.</param>
    /// <param name="axes">The axes to shift.</param>
    /// <returns>A shifted copy of x.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static float[] IfftShift(ReadOnlySpan<float> x, ReadOnlySpan<int> shape, ReadOnlySpan<int> axes)
    {
        int n = Cx(x, "x");
        nuint[] sh = Sz(shape, "shape");
        nuint[] ax = Sz(axes, "axes");
        float[] o = x.ToArray();
        Detail d = default;
        fixed (float* po = o)
        fixed (nuint* psh = sh, pax = ax)
        {
            Check(Native.IfftshiftF32(po, (nuint)n, psh, (nuint)sh.Length, pax, (nuint)ax.Length, &d), &d);
        }

        return o;
    }

    /// <summary>Amplitude and phase of a complex value, by the first derivative.</summary>
    /// <param name="re">Real part.</param>
    /// <param name="im">Imaginary part.</param>
    /// <param name="varRe">Variance of the real part.</param>
    /// <param name="varIm">Variance of the imaginary part.</param>
    /// <param name="covariance">Covariance of the two parts.</param>
    /// <returns>Amplitude and phase (radians) with standard uncertainties.</returns>
    /// <exception cref="SpectralCoreException">The value is zero within its uncertainty.</exception>
    public static PolarValueF Polar(float re, float im, float varRe, float varIm, float covariance)
    {
        float* r = stackalloc float[4];
        Detail d = default;
        var value = new C32 { Re = re, Im = im };
        var variance = new Variance32 { Re = varRe, Im = varIm, Covariance = covariance };
        Check(Native.PolarF32(value, variance, r, &d), &d);
        return new PolarValueF(r[0], r[1], r[2], r[3]);
    }

}
