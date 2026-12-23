// Tests of the C# binding. Arguments: the path of tests/fixtures/values.tsv and the repository root.
// The exit code is not zero when a test fails.
using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.SpectralCore;

namespace RiceMath.SpectralCore.Tests;

internal static class Program
{
    private static readonly double Eps = Math.BitIncrement(1.0) - 1.0;

    private static int Main(string[] args)
    {
        try
        {
            string fixture = args.Length > 0 ? args[0] : "tests/fixtures/values.tsv";
            string root = args.Length > 1 ? args[1] : ".";
            string[] lines = File.ReadAllLines(fixture);
            int total = Replay(lines);
            if (total < 200)
            {
                throw new InvalidOperationException("too few rows: " + total);
            }

            Errors();
            Example();
            Threads(lines, total);
            Coverage(root);
            Console.WriteLine("csharp tests ok: " + total + " rows, 4 threads");
            return 0;
        }
        catch (Exception e)
        {
            Console.Error.WriteLine("FAIL: " + e);
            return 1;
        }
    }

    private static double[] Nums(string s)
    {
        if (s.Length == 0)
        {
            return [];
        }

        return s.Split(',').Select(p => double.Parse(p, CultureInfo.InvariantCulture)).ToArray();
    }

    private static int[] Ints(string s) => Nums(s).Select(v => (int)v).ToArray();

    private static float[] Narrow(double[] d) => d.Select(v => (float)v).ToArray();

    private static double[] Widen(float[] f) => f.Select(v => (double)v).ToArray();

    private static void Near(double[] got, double[] want, double eps, double scale, string what)
    {
        if (got.Length != want.Length)
        {
            throw new InvalidOperationException(what + ": length " + got.Length + " != " + want.Length);
        }

        double limit = eps * Eps * scale;
        for (int i = 0; i < got.Length; i++)
        {
            if (!(Math.Abs(got[i] - want[i]) <= limit))
            {
                throw new InvalidOperationException(what + ": " + got[i] + " != " + want[i]);
            }
        }
    }

    private static T P<T>(string s)
        where T : struct, Enum => Enum.Parse<T>(s, true);

    private static int Replay(string[] lines)
    {
        int count = 0;
        foreach (string line in lines)
        {
            if (line.Length == 0 || line.StartsWith('#') || line.StartsWith("function\t", StringComparison.Ordinal))
            {
                continue;
            }

            string[] f = line.Split('\t');
            string[] a = f[1].Split(';');
            double[] want = Nums(f[3]);
            double scale = f[4].Length == 0 ? 1.0 : double.Parse(f[4], CultureInfo.InvariantCulture);
            switch (f[0])
            {
                case "dft":
                    {
                        double[] x = Nums(a[2]);
                        var dir = P<Direction>(a[0]);
                        var norm = P<Norm>(a[1]);
                        Near(SpectralCore.DftDirect(x, dir, norm), want, 8, scale, "dft_direct");
                        Near(SpectralCore.Fft(x, dir, norm), want, 16, scale, "fft");
                        Near(Widen(SpectralCore.Fft(Narrow(x), dir, norm)), want, 16 * 1.0e8, scale, "fft f32");
                        break;
                    }

                case "rfft":
                    Near(SpectralCore.Rfft(Nums(a[0])), want, 16, scale, "rfft");
                    break;
                case "real_transform":
                    Near(SpectralCore.RealTransform(Nums(a[1]), P<Kind>(a[0])), want, 48, scale, "real_transform");
                    break;
                case "fftn":
                    Near(SpectralCore.Fftn(Nums(a[2]), Ints(a[0]), Ints(a[1])), want, 16, scale, "fftn");
                    break;
                case "mixed":
                    Near(
                        SpectralCore.TransformAxes(Nums(a[2]), Ints(a[0]), a[1].Split(',').Select(P<Axis>).ToArray()),
                        want,
                        16,
                        scale,
                        "transform_axes");
                    break;
                case "dft_u":
                    {
                        double[] sd = Nums(a[1]);
                        var dir = P<Direction>(a[0]);
                        double[] got = SpectralCore.DftDirectU(new double[sd.Length], sd, dir).Variance;
                        if (dir == Direction.Inverse)
                        {
                            // The rows have no factor; the inverse has 1 / n, so its square goes back out.
                            double n = sd.Length / 2.0;
                            for (int i = 0; i < got.Length; i++)
                            {
                                got[i] *= n * n;
                            }
                        }

                        Near(got, want, 16, scale, "dft_direct_u");
                        break;
                    }

                case "fftfreq":
                    Near(SpectralCore.FftFreq(int.Parse(a[0], CultureInfo.InvariantCulture), double.Parse(a[1], CultureInfo.InvariantCulture)), want, 0, 1.0, "fftfreq");
                    break;
                case "rfftfreq":
                    Near(SpectralCore.RfftFreq(int.Parse(a[0], CultureInfo.InvariantCulture), double.Parse(a[1], CultureInfo.InvariantCulture)), want, 0, 1.0, "rfftfreq");
                    break;
                case "next_fast_len":
                    {
                        long got = SpectralCore.NextFastLen(long.Parse(a[0], CultureInfo.InvariantCulture));
                        if (got != (long)want[0])
                        {
                            throw new InvalidOperationException("next_fast_len " + a[0] + ": " + got);
                        }

                        break;
                    }

                case "polar":
                    {
                        double[] v = Nums(f[1].Replace(';', ','));
                        PolarValue p = SpectralCore.Polar(v[0], v[1], v[2], v[3], v[4]);
                        double[] got = [p.Amplitude, p.AmplitudeStdDev, p.Phase, p.PhaseStdDev];
                        for (int i = 0; i < 4; i++)
                        {
                            if (!(Math.Abs(got[i] - want[i]) <= 1e-14 * (1 + Math.Abs(want[i]))))
                            {
                                throw new InvalidOperationException("polar " + got[i] + " != " + want[i]);
                            }
                        }

                        break;
                    }

                default:
                    throw new InvalidOperationException("unknown fixture function " + f[0]);
            }

            count++;
        }

        return count;
    }

    private static SpectralCoreException Expect(Action call, string what)
    {
        try
        {
            call();
        }
        catch (SpectralCoreException e)
        {
            return e;
        }

        throw new InvalidOperationException("no error for " + what);
    }

    private static void Errors()
    {
        var e1 = Expect(() => SpectralCore.FftU([1, 0, 2, 0], [-1.0, -1.0]), "a negative std_dev");
        if (e1.Kind != ErrorKind.InvalidInput || e1.Argument != "std_dev" || e1.Reason.Length == 0)
        {
            throw new InvalidOperationException("wrong error " + e1.Message);
        }

        var e2 = Expect(() => SpectralCore.Polar(0.0, 0.0, 1.0, 1.0, 0.0), "a zero value");
        if (e2.Kind != ErrorKind.InvalidInput || e2.Argument != "value")
        {
            throw new InvalidOperationException("wrong error " + e2.Message);
        }

        var e3 = Expect(() => SpectralCore.Fft(new double[3]), "an odd length");
        if (e3.Kind != ErrorKind.Length)
        {
            throw new InvalidOperationException("wrong error " + e3.Message);
        }

        var e4 = Expect(() => SpectralCore.Fftn(new double[8], [3], [0]), "a wrong shape");
        if (e4.Reason.Length == 0 && e4.Argument.Length == 0)
        {
            throw new InvalidOperationException("no detail in the error of fftn");
        }

        // The process is still alive and the library still works after an error.
        Near(SpectralCore.Fft(new double[] { 1, 0, 2, 0, 3, 0, 4, 0 }), [10, 0, -2, 2, -2, 0, -2, -2], 4, 10, "after error");
    }

    private static void Example()
    {
        double[] ex = SpectralCore.Fft(new double[] { 1, 0, 2, 0, 3, 0, 4, 0 });
        Near(ex, [10, 0, -2, 2, -2, 0, -2, -2], 4, 10, "example");
    }

    private static void Threads(string[] lines, int total)
    {
        var results = new int[4];
        var failures = new List<Exception>();
        var threads = new List<Thread>();
        for (int i = 0; i < 4; i++)
        {
            int k = i;
            var t = new Thread(() =>
            {
                try
                {
                    results[k] = Replay(lines);
                }
                catch (Exception e)
                {
                    lock (failures)
                    {
                        failures.Add(e);
                    }
                }
            });
            threads.Add(t);
            t.Start();
        }

        foreach (Thread t in threads)
        {
            t.Join();
        }

        if (failures.Count != 0 || results.Any(n => n != total))
        {
            throw new InvalidOperationException("thread failure: " + string.Join("; ", failures.Select(f => f.Message)));
        }
    }

    // Every function of the header has a method or a named reason in csharp/README.md.
    private static void Coverage(string root)
    {
        string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_spectral_core.h"));
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        MethodInfo[] methods = typeof(SpectralCore).GetMethods(BindingFlags.Public | BindingFlags.Static);
        var names = Regex.Matches(header, @"^\w+\s+rm_spectralcore_(\w+)\(", RegexOptions.Multiline)
            .Select(m => m.Groups[1].Value).ToList();
        if (names.Count < 40)
        {
            throw new InvalidOperationException("the header has too few functions: " + names.Count);
        }

        var missing = new List<string>();
        foreach (string name in names)
        {
            bool f32 = name.EndsWith("_f32", StringComparison.Ordinal);
            string baseName = (f32 ? name[..^4] : name).Replace("_", string.Empty, StringComparison.Ordinal);
            bool found = methods.Any(m =>
                string.Equals(m.Name, baseName, StringComparison.OrdinalIgnoreCase)
                && (m.GetParameters().Any(p => Uses(p.ParameterType, typeof(float))) == f32
                    || (!m.GetParameters().Any(p => Uses(p.ParameterType, typeof(float)) || Uses(p.ParameterType, typeof(double)))
                        && !f32)));
            if (!found && !readme.Contains("`" + name + "`", StringComparison.Ordinal))
            {
                missing.Add(name);
            }
        }

        if (missing.Count != 0)
        {
            throw new InvalidOperationException("no method and no reason in csharp/README.md for: " + string.Join(", ", missing));
        }
    }

    private static bool Uses(Type t, Type element)
    {
        if (t == element)
        {
            return true;
        }

        return t.IsGenericType && t.GetGenericArguments().Any(g => g == element);
    }
}
