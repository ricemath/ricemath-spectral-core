// The native entry points of the new real-transform functions.
using System.Runtime.InteropServices;

namespace RiceMath.SpectralCore;

internal static unsafe partial class Native
{
    [LibraryImport(Library, EntryPoint = "rm_spectralcore_hartley")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int Hartley(double* x, nuint xLen, int norm, double* result, nuint outLen, Detail* detail);
    [LibraryImport(Library, EntryPoint = "rm_spectralcore_inverse_hartley")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int InverseHartley(double* x, nuint xLen, int norm, double* result, nuint outLen, Detail* detail);
    [LibraryImport(Library, EntryPoint = "rm_spectralcore_mdct")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int Mdct(double* x, nuint xLen, double* window, nuint windowLen, double* result, nuint outLen, Detail* detail);
    [LibraryImport(Library, EntryPoint = "rm_spectralcore_imdct")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int Imdct(double* x, nuint xLen, double* window, nuint windowLen, double* result, nuint outLen, Detail* detail);
    [LibraryImport(Library, EntryPoint = "rm_spectralcore_walsh_hadamard")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int WalshHadamard(double* x, nuint xLen, int order, int norm, double* result, nuint outLen, Detail* detail);
    [LibraryImport(Library, EntryPoint = "rm_spectralcore_inverse_walsh_hadamard")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int InverseWalshHadamard(double* x, nuint xLen, int order, int norm, double* result, nuint outLen, Detail* detail);
    [LibraryImport(Library, EntryPoint = "rm_spectralcore_rfftn")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int Rfftn(double* x, nuint xLen, nuint* shape, nuint ndim, nuint* axes, nuint axesLen, int norm, double* result, nuint outLen, double* scratch, nuint scratchLen, Detail* detail);
    [LibraryImport(Library, EntryPoint = "rm_spectralcore_irfftn")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int Irfftn(double* x, nuint xLen, nuint* shape, nuint ndim, nuint* axes, nuint axesLen, int norm, double* result, nuint outLen, double* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_hartley_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int HartleyF32(float* x, nuint xLen, int norm, float* result, nuint outLen, Detail* detail);
    [LibraryImport(Library, EntryPoint = "rm_spectralcore_inverse_hartley_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int InverseHartleyF32(float* x, nuint xLen, int norm, float* result, nuint outLen, Detail* detail);
    [LibraryImport(Library, EntryPoint = "rm_spectralcore_mdct_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int MdctF32(float* x, nuint xLen, float* window, nuint windowLen, float* result, nuint outLen, Detail* detail);
    [LibraryImport(Library, EntryPoint = "rm_spectralcore_imdct_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int ImdctF32(float* x, nuint xLen, float* window, nuint windowLen, float* result, nuint outLen, Detail* detail);
    [LibraryImport(Library, EntryPoint = "rm_spectralcore_walsh_hadamard_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int WalshHadamardF32(float* x, nuint xLen, int order, int norm, float* result, nuint outLen, Detail* detail);
    [LibraryImport(Library, EntryPoint = "rm_spectralcore_inverse_walsh_hadamard_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int InverseWalshHadamardF32(float* x, nuint xLen, int order, int norm, float* result, nuint outLen, Detail* detail);
    [LibraryImport(Library, EntryPoint = "rm_spectralcore_rfftn_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int RfftnF32(float* x, nuint xLen, nuint* shape, nuint ndim, nuint* axes, nuint axesLen, int norm, float* result, nuint outLen, float* scratch, nuint scratchLen, Detail* detail);
    [LibraryImport(Library, EntryPoint = "rm_spectralcore_irfftn_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int IrfftnF32(float* x, nuint xLen, nuint* shape, nuint ndim, nuint* axes, nuint axesLen, int norm, float* result, nuint outLen, float* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_hartley_u")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int HartleyU(double* x, nuint xLen, double* stdDev, nuint stdDevLen, int norm, double* result, nuint outLen, double* outStdDev, nuint outStdDevLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_rfftn_u")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int RfftnU(double* x, nuint xLen, double* stdDev, nuint stdDevLen, nuint* shape, nuint ndim, nuint* axes, nuint axesLen, int norm, double* result, nuint outLen, double* variance, nuint varianceLen, double* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_irfftn_u")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int IrfftnU(double* x, nuint xLen, double* stdDev, nuint stdDevLen, nuint* shape, nuint ndim, nuint* axes, nuint axesLen, int norm, double* result, nuint outLen, double* outStdDev, nuint outStdDevLen, double* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_rfftn_scratch_len")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial nuint RfftnScratchLen(nuint* shape, nuint ndim, nuint* axes, nuint axesLen);

    [LibraryImport(Library, EntryPoint = "rm_spectralcore_irfftn_scratch_len")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial nuint IrfftnScratchLen(nuint* shape, nuint ndim, nuint* axes, nuint axesLen);
}
