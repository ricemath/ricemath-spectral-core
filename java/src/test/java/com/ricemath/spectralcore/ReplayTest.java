package com.ricemath.spectralcore;

import com.ricemath.spectralcore.SpectralCore.Axis;
import com.ricemath.spectralcore.SpectralCore.Direction;
import com.ricemath.spectralcore.SpectralCore.Kind;
import com.ricemath.spectralcore.SpectralCore.Norm;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;

/** Replays tests/fixtures/values.tsv, checks errors and calls from four threads. Argument: the fixture file. */
public final class ReplayTest {
    private static final double EPS = Math.ulp(1.0);

    private ReplayTest() {
    }

    private static double[] nums(String s) {
        if (s.isEmpty()) {
            return new double[0];
        }
        String[] p = s.split(",");
        double[] r = new double[p.length];
        for (int i = 0; i < p.length; i++) {
            r[i] = Double.parseDouble(p[i]);
        }
        return r;
    }

    private static int[] ints(String s) {
        double[] d = nums(s);
        int[] r = new int[d.length];
        for (int i = 0; i < d.length; i++) {
            r[i] = (int) d[i];
        }
        return r;
    }

    private static void near(double[] got, double[] want, double eps, double scale, String what) {
        if (got.length != want.length) {
            throw new AssertionError(what + ": length " + got.length + " != " + want.length);
        }
        double limit = eps * EPS * scale;
        for (int i = 0; i < got.length; i++) {
            if (Math.abs(got[i] - want[i]) > limit) {
                throw new AssertionError(what + ": " + got[i] + " != " + want[i]);
            }
        }
    }

    private static double[] widen(float[] f) {
        double[] r = new double[f.length];
        for (int i = 0; i < f.length; i++) {
            r[i] = f[i];
        }
        return r;
    }

    private static float[] narrow(double[] d) {
        float[] r = new float[d.length];
        for (int i = 0; i < d.length; i++) {
            r[i] = (float) d[i];
        }
        return r;
    }

    private static Direction dir(String s) {
        return Direction.valueOf(s.toUpperCase(Locale.ROOT));
    }

    private static Norm norm(String s) {
        return Norm.valueOf(s.toUpperCase(Locale.ROOT));
    }

    private static Kind kind(String s) {
        return Kind.valueOf(s.toUpperCase(Locale.ROOT));
    }

    private static Axis[] axes(String s) {
        String[] p = s.split(",");
        Axis[] r = new Axis[p.length];
        for (int i = 0; i < p.length; i++) {
            r[i] = Axis.valueOf(p[i].toUpperCase(Locale.ROOT));
        }
        return r;
    }

    private static int replay(List<String> lines) {
        int count = 0;
        for (String line : lines) {
            if (line.isEmpty() || line.startsWith("#") || line.startsWith("function\t")) {
                continue;
            }
            String[] f = line.split("\t", -1);
            String[] a = f[1].split(";", -1);
            double[] want = nums(f[3]);
            double scale = f[4].isEmpty() ? 1.0 : Double.parseDouble(f[4]);
            switch (f[0]) {
                case "dft" -> {
                    double[] x = nums(a[2]);
                    near(SpectralCore.dftDirect(x, dir(a[0]), norm(a[1])), want, 8, scale, "dft_direct");
                    near(SpectralCore.fft(x, dir(a[0]), norm(a[1])), want, 16, scale, "fft");
                    near(widen(SpectralCore.fft(narrow(x), dir(a[0]), norm(a[1]))), want, 16 * 1.0e8, scale,
                        "fft f32");
                }
                case "rfft" -> near(SpectralCore.rfft(nums(a[0]), Norm.BACKWARD), want, 16, scale, "rfft");
                case "real_transform" -> near(SpectralCore.realTransform(nums(a[1]), kind(a[0]), Norm.BACKWARD),
                    want, 48, scale, "real_transform");
                case "fftn" -> near(SpectralCore.fftn(nums(a[2]), ints(a[0]), ints(a[1]), Direction.FORWARD,
                    Norm.BACKWARD), want, 16, scale, "fftn");
                case "mixed" -> near(SpectralCore.transformAxes(nums(a[2]), ints(a[0]), axes(a[1]), Norm.BACKWARD),
                    want, 16, scale, "transform_axes");
                case "dft_u" -> {
                    double[] sd = nums(a[1]);
                    double[] zeros = new double[sd.length];
                    double[] got = SpectralCore.dftDirectU(zeros, sd, dir(a[0]), Norm.BACKWARD).variance();
                    if (dir(a[0]) == Direction.INVERSE) {
                        // The rows have no factor; the inverse has 1 / n, so its square goes back out.
                        double n = sd.length / 2.0;
                        for (int i = 0; i < got.length; i++) {
                            got[i] *= n * n;
                        }
                    }
                    near(got, want, 16, scale, "dft_direct_u");
                }
                case "fftfreq" -> near(SpectralCore.fftfreq(Integer.parseInt(a[0]), Double.parseDouble(a[1])), want,
                    0, 1.0, "fftfreq");
                case "rfftfreq" -> near(SpectralCore.rfftfreq(Integer.parseInt(a[0]), Double.parseDouble(a[1])), want,
                    0, 1.0, "rfftfreq");
                case "next_fast_len" -> {
                    long got = SpectralCore.nextFastLen(Long.parseLong(a[0]));
                    if (got != (long) want[0]) {
                        throw new AssertionError("next_fast_len " + a[0] + ": " + got);
                    }
                }
                case "polar" -> {
                    double[] v = nums(f[1].replace(';', ','));
                    SpectralCore.Polar p = SpectralCore.polar(v[0], v[1], v[2], v[3], v[4]);
                    double[] got = {p.amplitude(), p.amplitudeStdDev(), p.phase(), p.phaseStdDev()};
                    for (int i = 0; i < 4; i++) {
                        if (Math.abs(got[i] - want[i]) > 1e-14 * (1 + Math.abs(want[i]))) {
                            throw new AssertionError("polar " + got[i] + " != " + want[i]);
                        }
                    }
                }
                default -> throw new AssertionError("unknown fixture function " + f[0]);
            }
            count++;
        }
        return count;
    }

    private static void errors() {
        try {
            SpectralCore.fftU(new double[] {1, 0, 2, 0}, new double[] {-1.0, -1.0}, Direction.FORWARD, Norm.BACKWARD);
            throw new AssertionError("no error for a negative std_dev");
        } catch (SpectralException e) {
            if (e.kind() != SpectralException.Kind.INVALID_INPUT || !e.argument().equals("std_dev")
                || e.reason().isEmpty()) {
                throw new AssertionError("wrong error " + e.getMessage());
            }
        }
        try {
            SpectralCore.polar(0.0, 0.0, 1.0, 1.0, 0.0);
            throw new AssertionError("no error for a zero value");
        } catch (SpectralException e) {
            if (e.kind() != SpectralException.Kind.INVALID_INPUT || !e.argument().equals("value")) {
                throw new AssertionError("wrong error " + e.getMessage());
            }
        }
        try {
            SpectralCore.fft(new double[3], Direction.FORWARD, Norm.BACKWARD);
            throw new AssertionError("no error for an odd length");
        } catch (SpectralException e) {
            if (e.kind() != SpectralException.Kind.LENGTH) {
                throw new AssertionError("wrong error " + e.getMessage());
            }
        }
    }

    /**
     * Run the tests.
     *
     * @param args the path of values.tsv
     * @throws IOException when the file cannot be read
     * @throws InterruptedException when a thread is interrupted
     */
    public static void main(String[] args) throws IOException, InterruptedException {
        List<String> lines = Files.readAllLines(Path.of(args[0]));
        int total = replay(lines);
        if (total < 200) {
            throw new AssertionError("too few rows: " + total);
        }
        errors();
        double[] ex = SpectralCore.fft(new double[] {1, 0, 2, 0, 3, 0, 4, 0}, Direction.FORWARD, Norm.BACKWARD);
        near(ex, new double[] {10, 0, -2, 2, -2, 0, -2, -2}, 4, 10, "example");
        List<Integer> results = new ArrayList<>();
        List<Throwable> failures = new ArrayList<>();
        List<Thread> threads = new ArrayList<>();
        for (int i = 0; i < 4; i++) {
            Thread t = new Thread(() -> {
                try {
                    int n = replay(lines);
                    synchronized (results) {
                        results.add(n);
                    }
                } catch (Throwable e) {
                    synchronized (failures) {
                        failures.add(e);
                    }
                }
            });
            threads.add(t);
            t.start();
        }
        for (Thread t : threads) {
            t.join();
        }
        if (!failures.isEmpty() || results.size() != 4 || results.stream().anyMatch(n -> n != total)) {
            throw new AssertionError("thread failure: " + failures);
        }
        System.out.println("ReplayTest ok: " + total + " rows, 4 threads");
    }
}
