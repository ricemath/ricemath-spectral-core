// The native entry points of the C library, one for each function of the header.
using System.Runtime.InteropServices;

namespace RiceMath.SpectralCore;

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct Detail
{
    public int Kind;
    public fixed byte Argument[32];
    public fixed byte Reason[64];
}

[StructLayout(LayoutKind.Sequential)]
internal struct C64
{
    public double Re;
    public double Im;
}

[StructLayout(LayoutKind.Sequential)]
internal struct Variance64
{
    public double Re;
    public double Im;
    public double Covariance;
}

[StructLayout(LayoutKind.Sequential)]
internal struct C32
{
    public float Re;
    public float Im;
}

[StructLayout(LayoutKind.Sequential)]
internal struct Variance32
{
    public float Re;
    public float Im;
    public float Covariance;
}

internal static unsafe partial class Native
{
    internal const string Library = "ricemath_spectral_core_capi";

    static Native()
    {
        Loader.Install();
    }

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_dft_direct")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int DftDirect(double* x, nuint xLen, int direction, int norm, double* result, nuint outLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_dft_direct_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int DftDirectF32(float* x, nuint xLen, int direction, int norm, float* result, nuint outLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_dft_direct_u")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int DftDirectU(double* x, nuint xLen, double* stdDev, nuint stdDevLen, int direction, int norm, double* result, nuint outLen, double* variance, nuint varianceLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_dft_direct_u_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int DftDirectUF32(float* x, nuint xLen, float* stdDev, nuint stdDevLen, int direction, int norm, float* result, nuint outLen, float* variance, nuint varianceLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_fft")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int Fft(double* x, nuint xLen, int direction, int norm, double* result, nuint outLen, double* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_fft_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int FftF32(float* x, nuint xLen, int direction, int norm, float* result, nuint outLen, float* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_fft_u")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int FftU(double* x, nuint xLen, double* stdDev, nuint stdDevLen, int direction, int norm, double* result, nuint outLen, double* variance, nuint varianceLen, double* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_fft_u_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int FftUF32(float* x, nuint xLen, float* stdDev, nuint stdDevLen, int direction, int norm, float* result, nuint outLen, float* variance, nuint varianceLen, float* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_rfft")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int Rfft(double* x, nuint xLen, int norm, double* result, nuint outLen, double* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_rfft_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int RfftF32(float* x, nuint xLen, int norm, float* result, nuint outLen, float* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_rfft_u")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int RfftU(double* x, nuint xLen, double* stdDev, nuint stdDevLen, int norm, double* result, nuint outLen, double* variance, nuint varianceLen, double* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_rfft_u_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int RfftUF32(float* x, nuint xLen, float* stdDev, nuint stdDevLen, int norm, float* result, nuint outLen, float* variance, nuint varianceLen, float* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_irfft")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int Irfft(double* x, nuint xLen, int norm, double* result, nuint outLen, double* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_irfft_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int IrfftF32(float* x, nuint xLen, int norm, float* result, nuint outLen, float* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_irfft_u")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int IrfftU(double* x, nuint xLen, double* stdDev, nuint stdDevLen, int norm, double* result, nuint outLen, double* outStdDev, nuint outStdDevLen, double* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_irfft_u_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int IrfftUF32(float* x, nuint xLen, float* stdDev, nuint stdDevLen, int norm, float* result, nuint outLen, float* outStdDev, nuint outStdDevLen, float* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_real_transform")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int RealTransform(double* x, nuint xLen, int kind, int norm, double* result, nuint outLen, double* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_real_transform_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int RealTransformF32(float* x, nuint xLen, int kind, int norm, float* result, nuint outLen, float* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_inverse_real_transform")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int InverseRealTransform(double* x, nuint xLen, int kind, int norm, double* result, nuint outLen, double* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_inverse_real_transform_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int InverseRealTransformF32(float* x, nuint xLen, int kind, int norm, float* result, nuint outLen, float* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_real_transform_u")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int RealTransformU(double* x, nuint xLen, double* stdDev, nuint stdDevLen, int kind, int norm, double* result, nuint outLen, double* outStdDev, nuint outStdDevLen, double* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_real_transform_u_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int RealTransformUF32(float* x, nuint xLen, float* stdDev, nuint stdDevLen, int kind, int norm, float* result, nuint outLen, float* outStdDev, nuint outStdDevLen, float* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_fftn")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int Fftn(double* x, nuint xLen, nuint* shape, nuint ndim, nuint* axes, nuint axesLen, int direction, int norm, double* result, nuint outLen, double* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_fftn_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int FftnF32(float* x, nuint xLen, nuint* shape, nuint ndim, nuint* axes, nuint axesLen, int direction, int norm, float* result, nuint outLen, float* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_fftn_u")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int FftnU(double* x, nuint xLen, double* stdDev, nuint stdDevLen, nuint* shape, nuint ndim, nuint* axes, nuint axesLen, int direction, int norm, double* result, nuint outLen, double* variance, nuint varianceLen, double* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_fftn_u_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int FftnUF32(float* x, nuint xLen, float* stdDev, nuint stdDevLen, nuint* shape, nuint ndim, nuint* axes, nuint axesLen, int direction, int norm, float* result, nuint outLen, float* variance, nuint varianceLen, float* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_fftfreq")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int Fftfreq(double spacing, double* result, nuint outLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_fftfreq_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int FftfreqF32(float spacing, float* result, nuint outLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_rfftfreq")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int Rfftfreq(nuint n, double spacing, double* result, nuint outLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_rfftfreq_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int RfftfreqF32(nuint n, float spacing, float* result, nuint outLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_fftshift")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int Fftshift(double* x, nuint xLen, nuint* shape, nuint ndim, nuint* axes, nuint axesLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_fftshift_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int FftshiftF32(float* x, nuint xLen, nuint* shape, nuint ndim, nuint* axes, nuint axesLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_ifftshift")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int Ifftshift(double* x, nuint xLen, nuint* shape, nuint ndim, nuint* axes, nuint axesLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_ifftshift_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int IfftshiftF32(float* x, nuint xLen, nuint* shape, nuint ndim, nuint* axes, nuint axesLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_transform_axes")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int TransformAxes(double* x, nuint xLen, nuint* shape, nuint ndim, int* kinds, nuint kindsLen, int norm, double* result, nuint outLen, double* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_transform_axes_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int TransformAxesF32(float* x, nuint xLen, nuint* shape, nuint ndim, int* kinds, nuint kindsLen, int norm, float* result, nuint outLen, float* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_transform_axes_u")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int TransformAxesU(double* x, nuint xLen, double* stdDev, nuint stdDevLen, nuint* shape, nuint ndim, int* kinds, nuint kindsLen, int norm, double* result, nuint outLen, double* variance, nuint varianceLen, double* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_transform_axes_u_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int TransformAxesUF32(float* x, nuint xLen, float* stdDev, nuint stdDevLen, nuint* shape, nuint ndim, int* kinds, nuint kindsLen, int norm, float* result, nuint outLen, float* variance, nuint varianceLen, float* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_fft_batch")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int FftBatch(double* x, nuint xLen, nuint* offsets, nuint offsetsLen, int direction, int norm, double* result, nuint outLen, double* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_fft_batch_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int FftBatchF32(float* x, nuint xLen, nuint* offsets, nuint offsetsLen, int direction, int norm, float* result, nuint outLen, float* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_fft_batch_u")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int FftBatchU(double* x, nuint xLen, double* stdDev, nuint stdDevLen, nuint* offsets, nuint offsetsLen, int direction, int norm, double* result, nuint outLen, double* variance, nuint varianceLen, double* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_fft_batch_u_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int FftBatchUF32(float* x, nuint xLen, float* stdDev, nuint stdDevLen, nuint* offsets, nuint offsetsLen, int direction, int norm, float* result, nuint outLen, float* variance, nuint varianceLen, float* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_polar")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int Polar(C64 value, Variance64 variance, double* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_polar_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int PolarF32(C32 value, Variance32 variance, float* result, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_fft_scratch_len")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial nuint FftScratchLen(nuint n);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_real_scratch_len")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial nuint RealScratchLen(nuint n, int kind);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_fftn_scratch_len")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial nuint FftnScratchLen(nuint* shape, nuint ndim, nuint* axes, nuint axesLen);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_transform_axes_scratch_len")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial nuint TransformAxesScratchLen(nuint* shape, nuint ndim, int* kinds, nuint kindsLen);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_fft_batch_scratch_len")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial nuint FftBatchScratchLen(nuint* offsets, nuint offsetsLen);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_next_fast_len")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int NextFastLen(nuint n, nuint* result, Detail* detail);

}
