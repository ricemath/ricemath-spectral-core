package com.ricemath.spectralcore;

import java.io.IOException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;
import java.util.TreeSet;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Each function of the C header has a Java method or an entry in the exception list. Argument: the repository root. */
public final class CoverageTest {
    /** Functions with no Java method, with the reason. The same list is in java/README.md. */
    private static final Map<String, String> EXCEPTIONS = Map.ofEntries(
        Map.entry("fft_scratch_len", "the methods size their own buffers"),
        Map.entry("real_scratch_len", "the methods size their own buffers"),
        Map.entry("fftn_scratch_len", "the methods size their own buffers"),
        Map.entry("transform_axes_scratch_len", "the methods size their own buffers"),
        Map.entry("fft_batch_scratch_len", "the methods size their own buffers"),
        Map.entry("rfftn", "no method in this language yet"),
        Map.entry("rfftn_f32", "no method in this language yet"),
        Map.entry("rfftn_u", "no method in this language yet"),
        Map.entry("rfftn_u_f32", "no method in this language yet"),
        Map.entry("irfftn", "no method in this language yet"),
        Map.entry("irfftn_f32", "no method in this language yet"),
        Map.entry("irfftn_u", "no method in this language yet"),
        Map.entry("irfftn_u_f32", "no method in this language yet"),
        Map.entry("hartley", "no method in this language yet"),
        Map.entry("hartley_f32", "no method in this language yet"),
        Map.entry("inverse_hartley", "no method in this language yet"),
        Map.entry("inverse_hartley_f32", "no method in this language yet"),
        Map.entry("hartley_u", "no method in this language yet"),
        Map.entry("hartley_u_f32", "no method in this language yet"),
        Map.entry("mdct", "no method in this language yet"),
        Map.entry("mdct_f32", "no method in this language yet"),
        Map.entry("imdct", "no method in this language yet"),
        Map.entry("imdct_f32", "no method in this language yet"),
        Map.entry("walsh_hadamard", "no method in this language yet"),
        Map.entry("walsh_hadamard_f32", "no method in this language yet"),
        Map.entry("inverse_walsh_hadamard", "no method in this language yet"),
        Map.entry("inverse_walsh_hadamard_f32", "no method in this language yet"),
        Map.entry("rfftn_scratch_len", "no method in this language yet"),
        Map.entry("irfftn_scratch_len", "no method in this language yet"));

    private CoverageTest() {
    }

    private static String lowerCamel(String n) {
        String[] p = n.split("_");
        StringBuilder b = new StringBuilder(p[0]);
        for (int i = 1; i < p.length; i++) {
            b.append(Character.toUpperCase(p[i].charAt(0))).append(p[i].substring(1));
        }
        return b.toString();
    }

    /**
     * Run the test.
     *
     * @param args the repository root
     * @throws IOException when the header cannot be read
     */
    public static void main(String[] args) throws IOException {
        Path root = Path.of(args[0]);
        String header = Files.readString(root.resolve("capi/include/ricemath_spectral_core.h"));
        String readme = Files.readString(root.resolve("java/README.md"));
        Matcher m = Pattern.compile("rm_spectralcore_(\\w+)\\(").matcher(header);
        TreeSet<String> names = new TreeSet<>();
        while (m.find()) {
            names.add(m.group(1));
        }
        if (names.size() < 50) {
            throw new AssertionError("header parse failed: " + names.size());
        }
        for (String name : names) {
            if (EXCEPTIONS.containsKey(name)) {
                if (!readme.contains("`" + name + "`")) {
                    throw new AssertionError(name + " has no reason in java/README.md");
                }
                continue;
            }
            boolean f32 = name.endsWith("_f32");
            String base = f32 ? name.substring(0, name.length() - 4) : name;
            boolean u = base.endsWith("_u");
            String java = lowerCamel(u ? base.substring(0, base.length() - 2) : base) + (u ? "U" : "");
            boolean found = false;
            for (Method method : SpectralCore.class.getMethods()) {
                if (!method.getName().equals(java)) {
                    continue;
                }
                boolean single = false;
                for (Class<?> c : method.getParameterTypes()) {
                    single |= c == float[].class || c == float.class;
                }
                if (single == f32 || name.equals("next_fast_len")) {
                    found = true;
                }
            }
            if (!found) {
                throw new AssertionError(name + ": no Java method " + java);
            }
            if (!readme.contains("`" + java + "`")) {
                throw new AssertionError(java + " is not in java/README.md");
            }
        }
        System.out.println("CoverageTest ok: " + names.size() + " functions");
    }
}
