// Finds the C library: the environment variable, then the library of the package, then the system search.
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.SpectralCore;

internal static class Loader
{
    internal const string Variable = "RICEMATH_SPECTRAL_CORE_LIB";

    internal static string FileName =>
        RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? "ricemath_spectral_core_capi.dll"
        : RuntimeInformation.IsOSPlatform(OSPlatform.OSX) ? "libricemath_spectral_core_capi.dylib"
        : "libricemath_spectral_core_capi.so";

    [ModuleInitializer]
    internal static void Install()
    {
        NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);
    }

    private static string Rid()
    {
        string os = RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? "win"
            : RuntimeInformation.IsOSPlatform(OSPlatform.OSX) ? "osx" : "linux";
        string arch = RuntimeInformation.OSArchitecture == Architecture.Arm64 ? "arm64" : "x64";
        return os + "-" + arch;
    }

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Library)
        {
            return 0;
        }

        string? file = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(file) && NativeLibrary.TryLoad(file, out nint handle))
        {
            return handle;
        }

        string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", Rid(), "native", FileName);
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out handle))
        {
            return handle;
        }

        string beside = Path.Combine(AppContext.BaseDirectory, FileName);
        if (File.Exists(beside) && NativeLibrary.TryLoad(beside, out handle))
        {
            return handle;
        }

        if (NativeLibrary.TryLoad(FileName, assembly, path, out handle) || NativeLibrary.TryLoad(name, assembly, path, out handle))
        {
            return handle;
        }

        throw new DllNotFoundException(
            "The C library of ricemath-spectral-core was not found. Set the environment variable " + Variable
            + " to the path of the file " + FileName + ".");
    }
}
