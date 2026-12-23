package com.ricemath.spectralcore;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashMap;
import java.util.Locale;
import java.util.Map;
import java.util.Optional;

/** The calls into the C library. Package-private: the public methods are in {@link SpectralCore}. */
final class Ffi {
    /** The system property that names the library file. */
    static final String PROPERTY = "ricemath.spectral-core.lib";
    /** The environment variable that names the library file. */
    static final String ENVIRONMENT = "RICEMATH_SPECTRAL_CORE_LIB";
    private static final String BASE = "ricemath_spectral_core_capi";

    private static final MemoryLayout C64 = MemoryLayout.structLayout(
        ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE);
    private static final MemoryLayout V64 = MemoryLayout.structLayout(
        ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE);
    private static final MemoryLayout C32 = MemoryLayout.structLayout(
        ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT);
    private static final MemoryLayout V32 = MemoryLayout.structLayout(
        ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT);

    /** Function name, then the result letter and the argument letters (P pointer, J size_t, I int32, D, F, structs c v C V). */
    private static final String[] TABLE = {
        "dft_direct", "IPJIIPJP",
        "dft_direct_f32", "IPJIIPJP",
        "dft_direct_u", "IPJPJIIPJPJP",
        "dft_direct_u_f32", "IPJPJIIPJPJP",
        "fft", "IPJIIPJPJP",
        "fft_f32", "IPJIIPJPJP",
        "fft_u", "IPJPJIIPJPJPJP",
        "fft_u_f32", "IPJPJIIPJPJPJP",
        "rfft", "IPJIPJPJP",
        "rfft_f32", "IPJIPJPJP",
        "rfft_u", "IPJPJIPJPJPJP",
        "rfft_u_f32", "IPJPJIPJPJPJP",
        "irfft", "IPJIPJPJP",
        "irfft_f32", "IPJIPJPJP",
        "irfft_u", "IPJPJIPJPJPJP",
        "irfft_u_f32", "IPJPJIPJPJPJP",
        "real_transform", "IPJIIPJPJP",
        "real_transform_f32", "IPJIIPJPJP",
        "inverse_real_transform", "IPJIIPJPJP",
        "inverse_real_transform_f32", "IPJIIPJPJP",
        "real_transform_u", "IPJPJIIPJPJPJP",
        "real_transform_u_f32", "IPJPJIIPJPJPJP",
        "fftn", "IPJPJPJIIPJPJP",
        "fftn_f32", "IPJPJPJIIPJPJP",
        "fftn_u", "IPJPJPJPJIIPJPJPJP",
        "fftn_u_f32", "IPJPJPJPJIIPJPJPJP",
        "fftfreq", "IDPJP",
        "fftfreq_f32", "IFPJP",
        "rfftfreq", "IJDPJP",
        "rfftfreq_f32", "IJFPJP",
        "fftshift", "IPJPJPJP",
        "fftshift_f32", "IPJPJPJP",
        "ifftshift", "IPJPJPJP",
        "ifftshift_f32", "IPJPJPJP",
        "transform_axes", "IPJPJPJIPJPJP",
        "transform_axes_f32", "IPJPJPJIPJPJP",
        "transform_axes_u", "IPJPJPJPJIPJPJPJP",
        "transform_axes_u_f32", "IPJPJPJPJIPJPJPJP",
        "fft_batch", "IPJPJIIPJPJP",
        "fft_batch_f32", "IPJPJIIPJPJP",
        "fft_batch_u", "IPJPJPJIIPJPJPJP",
        "fft_batch_u_f32", "IPJPJPJIIPJPJPJP",
        "polar", "IcvPP",
        "polar_f32", "ICVPP",
        "fft_scratch_len", "JJ",
        "real_scratch_len", "JJI",
        "fftn_scratch_len", "JPJPJ",
        "transform_axes_scratch_len", "JPJPJ",
        "fft_batch_scratch_len", "JPJ",
        "rfftn", "IPJPJPJIPJPJP",
        "rfftn_u", "IPJPJPJPJIPJPJPJP",
        "irfftn", "IPJPJPJIPJPJP",
        "irfftn_u", "IPJPJPJPJIPJPJPJP",
        "hartley", "IPJIPJP",
        "inverse_hartley", "IPJIPJP",
        "hartley_u", "IPJPJIPJPJP",
        "mdct", "IPJPJPJP",
        "imdct", "IPJPJPJP",
        "walsh_hadamard", "IPJIIPJP",
        "inverse_walsh_hadamard", "IPJIIPJP",
        "rfftn_f32", "IPJPJPJIPJPJP",
        "rfftn_u_f32", "IPJPJPJPJIPJPJPJP",
        "irfftn_f32", "IPJPJPJIPJPJP",
        "irfftn_u_f32", "IPJPJPJPJIPJPJPJP",
        "hartley_f32", "IPJIPJP",
        "inverse_hartley_f32", "IPJIPJP",
        "hartley_u_f32", "IPJPJIPJPJP",
        "mdct_f32", "IPJPJPJP",
        "imdct_f32", "IPJPJPJP",
        "walsh_hadamard_f32", "IPJIIPJP",
        "inverse_walsh_hadamard_f32", "IPJIIPJP",
        "rfftn_scratch_len", "JPJPJ",
        "irfftn_scratch_len", "JPJPJ",
        "next_fast_len", "IJPP"
    };

    private static final Map<String, MethodHandle> HANDLES = new HashMap<>();

    static {
        if (ValueLayout.ADDRESS.byteSize() != 8) {
            throw new UnsatisfiedLinkError("SpectralCore needs a 64-bit platform.");
        }
        load();
    }

    private Ffi() {
    }

    /** The platform name of this process: operating system, a dash and the architecture, such as linux-x86_64. */
    static String platform() {
        return platformOf(System.getProperty("os.name"), System.getProperty("os.arch"));
    }

    /** The platform name for an operating system name and an architecture name of the Java runtime. */
    static String platformOf(String osName, String osArch) {
        String os = osName.toLowerCase(Locale.ROOT);
        if (os.startsWith("mac") || os.startsWith("darwin")) {
            os = "macos";
        } else if (os.startsWith("windows")) {
            os = "windows";
        } else if (os.startsWith("linux")) {
            os = "linux";
        } else {
            os = os.replace(' ', '-');
        }
        String arch = osArch.toLowerCase(Locale.ROOT);
        if (arch.equals("amd64") || arch.equals("x86_64")) {
            arch = "x86_64";
        } else if (arch.equals("arm64") || arch.equals("aarch64")) {
            arch = "aarch64";
        }
        return os + "-" + arch;
    }

    /** The library file name of a platform. */
    static String fileNameOf(String platform) {
        if (platform.startsWith("windows-")) {
            return BASE + ".dll";
        }
        if (platform.startsWith("macos-")) {
            return "lib" + BASE + ".dylib";
        }
        return "lib" + BASE + ".so";
    }

    /** The error text for a platform that the jar does not hold. */
    static String missingPlatformMessage(String platform) {
        return "The jar holds no C library for the platform " + platform + ". Set the system property "
            + PROPERTY + " or the environment variable " + ENVIRONMENT + " to a library file "
            + fileNameOf(platform) + " that you built for this platform.";
    }

    private static String fileName() {
        return fileNameOf(platform());
    }

    @SuppressWarnings("restricted")
    private static SymbolLookup find() {
        String prop = System.getProperty(PROPERTY);
        if (prop != null && !prop.isEmpty()) {
            return SymbolLookup.libraryLookup(Path.of(prop), Arena.global());
        }
        String env = System.getenv(ENVIRONMENT);
        if (env != null && !env.isEmpty()) {
            return SymbolLookup.libraryLookup(Path.of(env), Arena.global());
        }
        String platform = platform();
        String resource = "/native/" + platform + "/" + fileNameOf(platform);
        try (InputStream in = Ffi.class.getResourceAsStream(resource)) {
            if (in == null) {
                throw new UnsatisfiedLinkError(missingPlatformMessage(platform));
            }
            Path dir = Files.createTempDirectory("ricemath-spectral-core");
            Path file = dir.resolve(fileNameOf(platform));
            file.toFile().deleteOnExit();
            dir.toFile().deleteOnExit();
            Files.copy(in, file);
            SymbolLookup lookup = SymbolLookup.libraryLookup(file, Arena.global());
            try {
                Files.deleteIfExists(file);
            } catch (IOException e) {
                // A loaded file cannot be removed on Windows: the exit hook removes it.
            }
            return lookup;
        } catch (IOException e) {
            throw new UnsatisfiedLinkError("Cannot unpack " + resource + ": " + e.getMessage()
                + ". Set the system property " + PROPERTY + ".");
        }
    }

    private static MemoryLayout layoutOf(char c) {
        return switch (c) {
            case 'P' -> ValueLayout.ADDRESS;
            case 'J' -> ValueLayout.JAVA_LONG;
            case 'I' -> ValueLayout.JAVA_INT;
            case 'D' -> ValueLayout.JAVA_DOUBLE;
            case 'F' -> ValueLayout.JAVA_FLOAT;
            case 'c' -> C64;
            case 'v' -> V64;
            case 'C' -> C32;
            case 'V' -> V32;
            default -> throw new IllegalStateException("bad letter " + c);
        };
    }

    @SuppressWarnings("restricted")
    private static void load() {
        SymbolLookup lookup;
        try {
            lookup = find();
        } catch (IllegalArgumentException | IllegalStateException e) {
            throw new UnsatisfiedLinkError("Cannot load the library " + fileName() + ". Set the system property "
                + PROPERTY + " or the environment variable " + ENVIRONMENT + " to the file " + fileName()
                + ". Cause: " + e.getMessage());
        }
        Linker linker = Linker.nativeLinker();
        for (int i = 0; i < TABLE.length; i += 2) {
            String name = "rm_spectralcore_" + TABLE[i];
            String sig = TABLE[i + 1];
            MemoryLayout[] args = new MemoryLayout[sig.length() - 1];
            for (int k = 1; k < sig.length(); k++) {
                args[k - 1] = layoutOf(sig.charAt(k));
            }
            FunctionDescriptor fd = FunctionDescriptor.of(layoutOf(sig.charAt(0)), args);
            Optional<MemorySegment> sym = lookup.find(name);
            if (sym.isEmpty()) {
                throw new UnsatisfiedLinkError("The library " + fileName() + " has no function " + name
                    + ". Set the system property " + PROPERTY + " or the environment variable " + ENVIRONMENT
                    + " to the right file.");
            }
            HANDLES.put(name, linker.downcallHandle(sym.get(), fd));
        }
    }

    /** Call a function of the C library. Arguments must have the exact C types (long, int, double, float, segment). */
    static Object invoke(String name, Object... args) {
        MethodHandle h = HANDLES.get(name);
        try {
            return h.invokeWithArguments(args);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException(t);
        }
    }

    static int call(String name, Object... args) {
        return (Integer) invoke(name, args);
    }

    static long size(String name, Object... args) {
        return (Long) invoke(name, args);
    }

    static MemorySegment detail(Arena a) {
        return a.allocate(100, 4);
    }

    /** Turn a status into an exception; the status never goes back as a number. */
    static void check(int status, MemorySegment det) {
        if (status == 0) {
            return;
        }
        throw new SpectralException(SpectralException.Kind.fromCode(det.get(ValueLayout.JAVA_INT, 0) == 0 ? status
            : det.get(ValueLayout.JAVA_INT, 0)), text(det, 4, 32), text(det, 36, 64));
    }

    private static String text(MemorySegment s, long from, int max) {
        int n = 0;
        while (n < max && s.get(ValueLayout.JAVA_BYTE, from + n) != 0) {
            n++;
        }
        byte[] b = new byte[n];
        MemorySegment.copy(s, ValueLayout.JAVA_BYTE, from, b, 0, n);
        return new String(b, StandardCharsets.UTF_8);
    }

    static void count(int n, String name) {
        if (n < 0) {
            throw new SpectralException(SpectralException.Kind.INVALID_INPUT, name, "must not be negative");
        }
    }

    static int complexCount(double[] v, String name) {
        if ((v.length & 1) != 0) {
            throw new SpectralException(SpectralException.Kind.LENGTH, name, "length must be even (re, im pairs)");
        }
        return v.length / 2;
    }

    static int complexCount(float[] v, String name) {
        if ((v.length & 1) != 0) {
            throw new SpectralException(SpectralException.Kind.LENGTH, name, "length must be even (re, im pairs)");
        }
        return v.length / 2;
    }

    static MemorySegment of(Arena a, double[] v) {
        MemorySegment s = a.allocate(8L * v.length, 8);
        MemorySegment.copy(v, 0, s, ValueLayout.JAVA_DOUBLE, 0, v.length);
        return s;
    }

    static MemorySegment of(Arena a, float[] v) {
        MemorySegment s = a.allocate(4L * v.length, 4);
        MemorySegment.copy(v, 0, s, ValueLayout.JAVA_FLOAT, 0, v.length);
        return s;
    }

    static MemorySegment zeros(Arena a, long bytes) {
        return a.allocate(bytes, 8);
    }

    static MemorySegment sizes(Arena a, int[] v) {
        MemorySegment s = a.allocate(8L * v.length, 8);
        for (int i = 0; i < v.length; i++) {
            if (v[i] < 0) {
                throw new SpectralException(SpectralException.Kind.INVALID_INPUT, "shape", "must not be negative");
            }
            s.setAtIndex(ValueLayout.JAVA_LONG, i, v[i]);
        }
        return s;
    }

    static MemorySegment axisCodes(Arena a, SpectralCore.Axis[] kinds) {
        MemorySegment s = a.allocate(4L * kinds.length, 4);
        for (int i = 0; i < kinds.length; i++) {
            s.setAtIndex(ValueLayout.JAVA_INT, i, kinds[i].code);
        }
        return s;
    }

    static double[] doubles(MemorySegment s, long n) {
        double[] r = new double[(int) n];
        MemorySegment.copy(s, ValueLayout.JAVA_DOUBLE, 0, r, 0, r.length);
        return r;
    }

    static float[] floats(MemorySegment s, long n) {
        float[] r = new float[(int) n];
        MemorySegment.copy(s, ValueLayout.JAVA_FLOAT, 0, r, 0, r.length);
        return r;
    }
}
