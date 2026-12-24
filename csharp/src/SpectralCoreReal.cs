// The Hartley, Walsh-Hadamard, MDCT and real n-dimensional functions.
namespace RiceMath.SpectralCore;

/// <summary>The order of the Walsh-Hadamard transform.</summary>
public enum WalshOrder
{
    /// <summary>Natural (Hadamard) order.</summary>
    Natural = 0,

    /// <summary>Sequency order.</summary>
    Sequency = 1,
}

public static unsafe partial class SpectralCore
{
    private static int HalfCount(ReadOnlySpan<int> shape, ReadOnlySpan<int> axes)
    {
        long total = 1;
        for (int i = 0; i < shape.Length; i++)
        {
            long len = shape[i];
            if (axes.Length > 0 && i == axes[^1])
            {
                len = (len / 2) + 1;
            }

            total *= len;
            if (len < 0 || total > int.MaxValue)
            {
                throw new SpectralCoreException(len < 0 ? ErrorKind.InvalidInput : ErrorKind.Overflow, "shape", "invalid or too large");
            }
        }

        return (int)total;
    }

    /// <summary>The discrete Hartley transform: <c>sum x[j] * (cos(2 pi j k / n) + sin(2 pi j k / n))</c>.</summary>
    /// <param name="x">Real input, not empty.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Real array of the same length.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input (empty, not finite).</exception>
    public static double[] Hartley(ReadOnlySpan<double> x, Norm norm = Norm.Backward)
    {
        int n = x.Length;
        var o = new double[n];
        Detail d = default;
        fixed (double* px = x, po = o)
        {
            Check(Native.Hartley(px, (nuint)n, (int)norm, po, (nuint)n, &d), &d);
        }

        return o;
    }

    /// <summary>The inverse discrete Hartley transform.</summary>
    /// <param name="x">Real input, not empty.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Real array of the same length.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static double[] InverseHartley(ReadOnlySpan<double> x, Norm norm = Norm.Backward)
    {
        int n = x.Length;
        var o = new double[n];
        Detail d = default;
        fixed (double* px = x, po = o)
        {
            Check(Native.InverseHartley(px, (nuint)n, (int)norm, po, (nuint)n, &d), &d);
        }

        return o;
    }

    /// <summary>The MDCT of a block of 2N samples to N coefficients.</summary>
    /// <param name="x">The block, even length 2N.</param>
    /// <param name="window">The window, length 2N.</param>
    /// <returns>N coefficients.</returns>
    /// <exception cref="SpectralCoreException">Odd or zero length, a window of another length, or a value not finite.</exception>
    public static double[] Mdct(ReadOnlySpan<double> x, ReadOnlySpan<double> window)
    {
        var o = new double[x.Length / 2];
        Detail d = default;
        fixed (double* px = x, pw = window, po = o)
        {
            Check(Native.Mdct(px, (nuint)x.Length, pw, (nuint)window.Length, po, (nuint)o.Length, &d), &d);
        }

        return o;
    }

    /// <summary>The inverse MDCT of N coefficients to a block of 2N samples. Overlap-add the blocks by N.</summary>
    /// <param name="x">N coefficients, not empty.</param>
    /// <param name="window">The window, length 2N.</param>
    /// <returns>A block of 2N samples.</returns>
    /// <exception cref="SpectralCoreException">Empty input, a window of another length, or a value not finite.</exception>
    public static double[] Imdct(ReadOnlySpan<double> x, ReadOnlySpan<double> window)
    {
        var o = new double[2 * x.Length];
        Detail d = default;
        fixed (double* px = x, pw = window, po = o)
        {
            Check(Native.Imdct(px, (nuint)x.Length, pw, (nuint)window.Length, po, (nuint)o.Length, &d), &d);
        }

        return o;
    }

    /// <summary>The Walsh-Hadamard transform.</summary>
    /// <param name="x">Real input; the length is a power of 2.</param>
    /// <param name="order">Natural or sequency order.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Real array of the same length.</returns>
    /// <exception cref="SpectralCoreException">The length is not a power of 2, or a value is not finite.</exception>
    public static double[] WalshHadamard(ReadOnlySpan<double> x, WalshOrder order = WalshOrder.Natural, Norm norm = Norm.Backward)
    {
        int n = x.Length;
        var o = new double[n];
        Detail d = default;
        fixed (double* px = x, po = o)
        {
            Check(Native.WalshHadamard(px, (nuint)n, (int)order, (int)norm, po, (nuint)n, &d), &d);
        }

        return o;
    }

    /// <summary>The inverse Walsh-Hadamard transform.</summary>
    /// <param name="x">Real input; the length is a power of 2.</param>
    /// <param name="order">Natural or sequency order.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Real array of the same length.</returns>
    /// <exception cref="SpectralCoreException">The length is not a power of 2, or a value is not finite.</exception>
    public static double[] InverseWalshHadamard(ReadOnlySpan<double> x, WalshOrder order = WalshOrder.Natural, Norm norm = Norm.Backward)
    {
        int n = x.Length;
        var o = new double[n];
        Detail d = default;
        fixed (double* px = x, po = o)
        {
            Check(Native.InverseWalshHadamard(px, (nuint)n, (int)order, (int)norm, po, (nuint)n, &d), &d);
        }

        return o;
    }

    /// <summary>The real Fourier transform over some axes; the last axis keeps n / 2 + 1 bins.</summary>
    /// <param name="x">Real input in C order.</param>
    /// <param name="shape">The shape of the real input.</param>
    /// <param name="axes">The axes to transform; the last one is the real axis.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Complex (re, im pairs) half spectrum in C order.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static double[] Rfftn(ReadOnlySpan<double> x, ReadOnlySpan<int> shape, ReadOnlySpan<int> axes, Norm norm = Norm.Backward)
    {
        nuint[] sh = Sz(shape, "shape");
        nuint[] ax = Sz(axes, "axes");
        int m = HalfCount(shape, axes);
        var o = new double[2 * m];
        Detail d = default;
        fixed (nuint* psh = sh, pax = ax)
        {
            nuint sl = Native.RfftnScratchLen(psh, (nuint)sh.Length, pax, (nuint)ax.Length);
            var sc = Scr<double>(sl);
            fixed (double* px = x, po = o, pc = sc)
            {
                Check(Native.Rfftn(px, (nuint)x.Length, psh, (nuint)sh.Length, pax, (nuint)ax.Length, (int)norm, po, (nuint)m, pc, sl, &d), &d);
            }
        }

        return o;
    }

    /// <summary>The inverse of <c>Rfftn</c>: a half spectrum to a real array.</summary>
    /// <param name="x">Complex (re, im pairs) half spectrum in C order.</param>
    /// <param name="shape">The shape of the real result.</param>
    /// <param name="axes">The axes to transform; the last one is the real axis.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Real array of the given shape.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static double[] Irfftn(ReadOnlySpan<double> x, ReadOnlySpan<int> shape, ReadOnlySpan<int> axes, Norm norm = Norm.Backward)
    {
        nuint[] sh = Sz(shape, "shape");
        nuint[] ax = Sz(axes, "axes");
        int cn = Cx(x, "x");
        long total = 1;
        foreach (int v in shape)
        {
            total *= v;
            if (total > int.MaxValue)
            {
                throw new SpectralCoreException(ErrorKind.Overflow, "shape", "too large");
            }
        }

        var o = new double[total];
        Detail d = default;
        fixed (nuint* psh = sh, pax = ax)
        {
            nuint sl = Native.IrfftnScratchLen(psh, (nuint)sh.Length, pax, (nuint)ax.Length);
            var sc = Scr<double>(sl);
            fixed (double* px = x, po = o, pc = sc)
            {
                Check(Native.Irfftn(px, (nuint)cn, psh, (nuint)sh.Length, pax, (nuint)ax.Length, (int)norm, po, (nuint)total, pc, sl, &d), &d);
            }
        }

        return o;
    }

    /// <summary>The discrete Hartley transform: <c>sum x[j] * (cos(2 pi j k / n) + sin(2 pi j k / n))</c>.</summary>
    /// <param name="x">Real input, not empty.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Real array of the same length.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input (empty, not finite).</exception>
    public static float[] Hartley(ReadOnlySpan<float> x, Norm norm = Norm.Backward)
    {
        int n = x.Length;
        var o = new float[n];
        Detail d = default;
        fixed (float* px = x, po = o)
        {
            Check(Native.HartleyF32(px, (nuint)n, (int)norm, po, (nuint)n, &d), &d);
        }

        return o;
    }

    /// <summary>The inverse discrete Hartley transform.</summary>
    /// <param name="x">Real input, not empty.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Real array of the same length.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static float[] InverseHartley(ReadOnlySpan<float> x, Norm norm = Norm.Backward)
    {
        int n = x.Length;
        var o = new float[n];
        Detail d = default;
        fixed (float* px = x, po = o)
        {
            Check(Native.InverseHartleyF32(px, (nuint)n, (int)norm, po, (nuint)n, &d), &d);
        }

        return o;
    }

    /// <summary>The MDCT of a block of 2N samples to N coefficients.</summary>
    /// <param name="x">The block, even length 2N.</param>
    /// <param name="window">The window, length 2N.</param>
    /// <returns>N coefficients.</returns>
    /// <exception cref="SpectralCoreException">Odd or zero length, a window of another length, or a value not finite.</exception>
    public static float[] Mdct(ReadOnlySpan<float> x, ReadOnlySpan<float> window)
    {
        var o = new float[x.Length / 2];
        Detail d = default;
        fixed (float* px = x, pw = window, po = o)
        {
            Check(Native.MdctF32(px, (nuint)x.Length, pw, (nuint)window.Length, po, (nuint)o.Length, &d), &d);
        }

        return o;
    }

    /// <summary>The inverse MDCT of N coefficients to a block of 2N samples. Overlap-add the blocks by N.</summary>
    /// <param name="x">N coefficients, not empty.</param>
    /// <param name="window">The window, length 2N.</param>
    /// <returns>A block of 2N samples.</returns>
    /// <exception cref="SpectralCoreException">Empty input, a window of another length, or a value not finite.</exception>
    public static float[] Imdct(ReadOnlySpan<float> x, ReadOnlySpan<float> window)
    {
        var o = new float[2 * x.Length];
        Detail d = default;
        fixed (float* px = x, pw = window, po = o)
        {
            Check(Native.ImdctF32(px, (nuint)x.Length, pw, (nuint)window.Length, po, (nuint)o.Length, &d), &d);
        }

        return o;
    }

    /// <summary>The Walsh-Hadamard transform.</summary>
    /// <param name="x">Real input; the length is a power of 2.</param>
    /// <param name="order">Natural or sequency order.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Real array of the same length.</returns>
    /// <exception cref="SpectralCoreException">The length is not a power of 2, or a value is not finite.</exception>
    public static float[] WalshHadamard(ReadOnlySpan<float> x, WalshOrder order = WalshOrder.Natural, Norm norm = Norm.Backward)
    {
        int n = x.Length;
        var o = new float[n];
        Detail d = default;
        fixed (float* px = x, po = o)
        {
            Check(Native.WalshHadamardF32(px, (nuint)n, (int)order, (int)norm, po, (nuint)n, &d), &d);
        }

        return o;
    }

    /// <summary>The inverse Walsh-Hadamard transform.</summary>
    /// <param name="x">Real input; the length is a power of 2.</param>
    /// <param name="order">Natural or sequency order.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Real array of the same length.</returns>
    /// <exception cref="SpectralCoreException">The length is not a power of 2, or a value is not finite.</exception>
    public static float[] InverseWalshHadamard(ReadOnlySpan<float> x, WalshOrder order = WalshOrder.Natural, Norm norm = Norm.Backward)
    {
        int n = x.Length;
        var o = new float[n];
        Detail d = default;
        fixed (float* px = x, po = o)
        {
            Check(Native.InverseWalshHadamardF32(px, (nuint)n, (int)order, (int)norm, po, (nuint)n, &d), &d);
        }

        return o;
    }

    /// <summary>The real Fourier transform over some axes; the last axis keeps n / 2 + 1 bins.</summary>
    /// <param name="x">Real input in C order.</param>
    /// <param name="shape">The shape of the real input.</param>
    /// <param name="axes">The axes to transform; the last one is the real axis.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Complex (re, im pairs) half spectrum in C order.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static float[] Rfftn(ReadOnlySpan<float> x, ReadOnlySpan<int> shape, ReadOnlySpan<int> axes, Norm norm = Norm.Backward)
    {
        nuint[] sh = Sz(shape, "shape");
        nuint[] ax = Sz(axes, "axes");
        int m = HalfCount(shape, axes);
        var o = new float[2 * m];
        Detail d = default;
        fixed (nuint* psh = sh, pax = ax)
        {
            nuint sl = Native.RfftnScratchLen(psh, (nuint)sh.Length, pax, (nuint)ax.Length);
            var sc = Scr<float>(sl);
            fixed (float* px = x, po = o, pc = sc)
            {
                Check(Native.RfftnF32(px, (nuint)x.Length, psh, (nuint)sh.Length, pax, (nuint)ax.Length, (int)norm, po, (nuint)m, pc, sl, &d), &d);
            }
        }

        return o;
    }

    /// <summary>The inverse of <c>Rfftn</c>: a half spectrum to a real array.</summary>
    /// <param name="x">Complex (re, im pairs) half spectrum in C order.</param>
    /// <param name="shape">The shape of the real result.</param>
    /// <param name="axes">The axes to transform; the last one is the real axis.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Real array of the given shape.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static float[] Irfftn(ReadOnlySpan<float> x, ReadOnlySpan<int> shape, ReadOnlySpan<int> axes, Norm norm = Norm.Backward)
    {
        nuint[] sh = Sz(shape, "shape");
        nuint[] ax = Sz(axes, "axes");
        int cn = Cx(x, "x");
        long total = 1;
        foreach (int v in shape)
        {
            total *= v;
            if (total > int.MaxValue)
            {
                throw new SpectralCoreException(ErrorKind.Overflow, "shape", "too large");
            }
        }

        var o = new float[total];
        Detail d = default;
        fixed (nuint* psh = sh, pax = ax)
        {
            nuint sl = Native.IrfftnScratchLen(psh, (nuint)sh.Length, pax, (nuint)ax.Length);
            var sc = Scr<float>(sl);
            fixed (float* px = x, po = o, pc = sc)
            {
                Check(Native.IrfftnF32(px, (nuint)cn, psh, (nuint)sh.Length, pax, (nuint)ax.Length, (int)norm, po, (nuint)total, pc, sl, &d), &d);
            }
        }

        return o;
    }

    /// <summary>The Hartley transform with the output uncertainty.</summary>
    /// <param name="x">Real input.</param>
    /// <param name="stdDev">Standard uncertainty: one value for each sample, or one for all.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Values and standard uncertainties.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static RealU HartleyU(ReadOnlySpan<double> x, ReadOnlySpan<double> stdDev, Norm norm = Norm.Backward)
    {
        int n = x.Length;
        var o = new double[n];
        var os = new double[n];
        Detail d = default;
        fixed (double* px = x, ps = stdDev, po = o, pq = os)
        {
            Check(Native.HartleyU(px, (nuint)n, ps, (nuint)stdDev.Length, (int)norm, po, (nuint)n, pq, (nuint)n, &d), &d);
        }

        return new RealU(o, os);
    }

    /// <summary>The real n-dimensional transform with the output uncertainty.</summary>
    /// <param name="x">Real input in C order.</param>
    /// <param name="stdDev">Standard uncertainty: one value for each sample, or one for all.</param>
    /// <param name="shape">The shape.</param>
    /// <param name="axes">The axes; the last one is the real axis.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Half spectrum and variances (3 values for each bin).</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static ComplexU RfftnU(ReadOnlySpan<double> x, ReadOnlySpan<double> stdDev, ReadOnlySpan<int> shape, ReadOnlySpan<int> axes, Norm norm = Norm.Backward)
    {
        nuint[] sh = Sz(shape, "shape");
        nuint[] ax = Sz(axes, "axes");
        int m = HalfCount(shape, axes);
        var o = new double[2 * m];
        var v = new double[3 * m];
        Detail d = default;
        fixed (nuint* psh = sh, pax = ax)
        {
            nuint sl = Native.RfftnScratchLen(psh, (nuint)sh.Length, pax, (nuint)ax.Length);
            var sc = Scr<double>(sl);
            fixed (double* px = x, ps = stdDev, po = o, pv = v, pc = sc)
            {
                Check(Native.RfftnU(px, (nuint)x.Length, ps, (nuint)stdDev.Length, psh, (nuint)sh.Length, pax, (nuint)ax.Length, (int)norm, po, (nuint)m, pv, (nuint)m, pc, sl, &d), &d);
            }
        }

        return new ComplexU(o, v);
    }

    /// <summary>The inverse real n-dimensional transform with the output uncertainty.</summary>
    /// <param name="x">Complex half spectrum (re, im pairs).</param>
    /// <param name="stdDev">Complex standard uncertainty: one value for each bin, or one for all.</param>
    /// <param name="shape">The shape of the real result.</param>
    /// <param name="axes">The axes; the last one is the real axis.</param>
    /// <param name="norm">The scale factor.</param>
    /// <returns>Values and standard uncertainties.</returns>
    /// <exception cref="SpectralCoreException">The C library rejects the input.</exception>
    public static RealU IrfftnU(ReadOnlySpan<double> x, ReadOnlySpan<double> stdDev, ReadOnlySpan<int> shape, ReadOnlySpan<int> axes, Norm norm = Norm.Backward)
    {
        nuint[] sh = Sz(shape, "shape");
        nuint[] ax = Sz(axes, "axes");
        int cn = Cx(x, "x");
        int sn = Cx(stdDev, "stdDev");
        long total = 1;
        foreach (int v in shape)
        {
            total *= v;
            if (total > int.MaxValue)
            {
                throw new SpectralCoreException(ErrorKind.Overflow, "shape", "too large");
            }
        }

        var o = new double[total];
        var os = new double[total];
        Detail d = default;
        fixed (nuint* psh = sh, pax = ax)
        {
            nuint sl = Native.IrfftnScratchLen(psh, (nuint)sh.Length, pax, (nuint)ax.Length);
            var sc = Scr<double>(sl);
            fixed (double* px = x, ps = stdDev, po = o, pq = os, pc = sc)
            {
                Check(Native.IrfftnU(px, (nuint)cn, ps, (nuint)sn, psh, (nuint)sh.Length, pax, (nuint)ax.Length, (int)norm, po, (nuint)total, pq, (nuint)total, pc, sl, &d), &d);
            }
        }

        return new RealU(o, os);
    }
}
