using System.Diagnostics;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.Expmath;

namespace RiceMath.Expmath.Tests;

/// <summary>Console tests: header coverage, fixture replay, errors, threads and the loader message.</summary>
internal static class Program
{
    private static readonly string[] Names =
    [
        "cf_terms", "convergents", "cf_value", "lll_reduce", "hermite_normal_form",
        "smith_normal_form", "integer_kernel", "solve_integer", "pade", "pade_eval",
        "series_reciprocal", "series_exp", "series_log", "pslq", "find_poly",
        "identify_linear", "sqrt_cf", "pell", "quadratic_cf", "pell_negative", "pell_nth",
        "pell_general", "pell_general_next", "farey_neighbors", "simplest_between",
        "best_rational", "rational_within",
    ];

    private static readonly string[] InputKinds =
    [
        "dd", "i", "i", "di", "di", "ddi", "ddi", "dddi", "d", "d", "d", "d", "d",
        "idd", "didd", "didd", "id", "i", "iiid", "i", "id", "iid", "i", "idd", "idid", "dd", "dd",
    ];

    private static readonly int[][] CPositions =
    [
        [0, 1], [0, 2, 4], [0], [0, 2], [0, 2], [0, 2, 3], [0, 2, 3], [0, 2, 3, 5],
        [0, 2, 4, 6], [0, 2, 4], [0, 2], [0, 2], [0, 2], [0, 2, 3, 4], [0, 1, 2, 3],
        [0, 1, 3, 4, 5], [0, 1], [0], [0, 1, 2, 3], [0], [0, 1], [0, 1, 2], [0, 1, 2],
        [0, 1, 2], [0, 1, 2, 3], [0, 1], [0, 1],
    ];

    private static void Require(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static int Main(string[] args)
    {
        if (args.Length > 0 && args[0] == "--loader-check")
        {
            return LoaderChild();
        }

        string replay = args.Length > 0 ? args[0] : "target/csharp-replay.tsv";
        (string, Action)[] tests =
        [
            ("header coverage", Coverage),
            ("fixture replay", () => Replay(replay)),
            ("errors", Errors),
            ("four threads", Threads),
            ("loader message", Loader),
        ];
        int failed = 0;
        foreach ((string name, Action run) in tests)
        {
            try
            {
                run();
                Console.WriteLine("PASS " + name);
            }
            catch (Exception e)
            {
                failed++;
                Console.WriteLine("FAIL " + name + ": " + e.Message);
            }
        }

        return failed == 0 ? 0 : 1;
    }

    private static string Pascal(string name)
    {
        return string.Concat(name.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));
    }

    /// <summary>Given each function of the header, when listed, then it has a method or a named reason.</summary>
    private static void Coverage()
    {
        string header = File.ReadAllText("capi/include/ricemath_expmath.h");
        string readme = File.ReadAllText("csharp/README.md");
        string[] methods = typeof(Expmath).GetMethods(BindingFlags.Public | BindingFlags.Static)
            .Select(m => m.Name).ToArray();
        MatchCollection found = Regex.Matches(header,
            @"^(?:int32_t |const char \*)(rm_expmath_(\w+))\(([^;]*)\);", RegexOptions.Multiline);
        foreach (Match m in found)
        {
            string c = m.Groups[1].Value;
            string name = m.Groups[2].Value;
            // The forms of this language come with its own task (docs/language-coverage.md).
            if (name.EndsWith("_ratio", StringComparison.Ordinal)
                || name.EndsWith("_i64", StringComparison.Ordinal) || name == "constant_dd_f32") continue;
            string parameters = m.Groups[3].Value;
            bool floatInput = Regex.IsMatch(parameters, @"const float \*|float \w+[,)]|float \w+$");
            string cs = Pascal(Regex.Replace(name, "_f32$", string.Empty))
                + (name.EndsWith("_f32", StringComparison.Ordinal) && !floatInput ? "F32" : string.Empty);
            bool exception = readme.Contains("`" + c + "`:", StringComparison.Ordinal);
            Require(methods.Contains(cs) || exception, "uncovered " + c);
            Require(exception || readme.Contains("`" + cs + "(", StringComparison.Ordinal), "undocumented " + cs);
        }

        Require(found.Count > 50, "header not parsed");
        Console.WriteLine("  " + found.Count + " functions of the header");
    }

    private static string Bits(long v) => ((ulong)v).ToString("x16", System.Globalization.CultureInfo.InvariantCulture);

    private static string D(double v) => Bits(BitConverter.DoubleToInt64Bits(v));

    private static void Add(List<string> act, long[] v) => act.AddRange(v.Select(Bits));

    private static void Add(List<string> act, ulong[] v) => act.AddRange(v.Select(x => Bits((long)x)));

    private static void Add(List<string> act, double[] v) => act.AddRange(v.Select(D));

    private static void Add(List<string> act, float[] v) => act.AddRange(v.Select(x => D(x)));

    private static double[] Dbl(double[] a, int s, int e) => a[s..e];

    private static float[] Flt(double[] a, int s, int e) => a[s..e].Select(x => (float)x).ToArray();

    private static long[] Lng(long[] a, int s, int e) => a[s..e];

    /// <summary>Call function n with the decoded inputs; return the bits of the outputs.</summary>
    private static List<string> Call(int n, bool f32, double[] a, long[] l)
    {
        int len = a.Length;
        List<string> act = [];
        int I(int j) => (int)l[j];
        switch (n)
        {
            case 0:
                {
                    long[] t = new long[I(1)];
                    Terms r = f32 ? Expmath.CfTerms((float)a[0], t) : Expmath.CfTerms(a[0], t);
                    act.Add(D(r.Count));
                    act.Add(D(r.Complete ? 1.0 : 0.0));
                    Add(act, t);
                    break;
                }

            case 1:
                {
                    long[] p = new long[len];
                    long[] q = new long[len];
                    Expmath.Convergents(Lng(l, 0, len), p, q);
                    Add(act, p);
                    Add(act, q);
                    break;
                }

            case 2:
                act.Add(D(f32 ? Expmath.CfValueF32(Lng(l, 0, len)) : Expmath.CfValue(Lng(l, 0, len))));
                break;
            case 3:
                {
                    long[] b = Lng(l, 1, len);
                    act.Add(D(Expmath.LllReduce(b, l[0])));
                    Add(act, b);
                    break;
                }

            case 4:
                {
                    long[] m = Lng(l, 1, len);
                    act.Add(D(f32 ? Expmath.HermiteNormalFormF32(m, l[0]) : Expmath.HermiteNormalForm(m, l[0])));
                    Add(act, m);
                    break;
                }

            case 5:
                {
                    long[] m = Lng(l, 2, len);
                    long[] diag = new long[I(1)];
                    act.Add(D(f32 ? Expmath.SmithNormalFormF32(m, l[0], diag) : Expmath.SmithNormalForm(m, l[0], diag)));
                    Add(act, diag);
                    Add(act, m);
                    break;
                }

            case 6:
                {
                    long[] k = new long[I(1)];
                    long[] m = Lng(l, 2, len);
                    act.Add(D(f32 ? Expmath.IntegerKernelF32(m, l[0], k) : Expmath.IntegerKernel(m, l[0], k)));
                    Add(act, k);
                    break;
                }

            case 7:
                {
                    long[] x = new long[I(2)];
                    long[] m = Lng(l, 3, len - I(1));
                    long[] b = Lng(l, len - I(1), len);
                    if (f32)
                    {
                        Expmath.SolveIntegerF32(m, l[0], b, x);
                    }
                    else
                    {
                        Expmath.SolveInteger(m, l[0], b, x);
                    }

                    Add(act, x);
                    break;
                }

            case 8:
                if (f32)
                {
                    float[] num = new float[I(0)], den = new float[I(1)], work = new float[I(2)];
                    Expmath.Pade(Flt(a, 3, len), num, den, work);
                    Add(act, num);
                    Add(act, den);
                }
                else
                {
                    double[] num = new double[I(0)], den = new double[I(1)], work = new double[I(2)];
                    Expmath.Pade(Dbl(a, 3, len), num, den, work);
                    Add(act, num);
                    Add(act, den);
                }

                break;
            case 9:
                {
                    int split = 2 + I(1);
                    act.Add(D(f32
                        ? Expmath.PadeEval(Flt(a, 2, split), Flt(a, split, len), (float)a[0])
                        : Expmath.PadeEval(Dbl(a, 2, split), Dbl(a, split, len), a[0])));
                    break;
                }

            case 10:
            case 11:
            case 12:
                if (f32)
                {
                    float[] o = new float[len];
                    float[] f = Flt(a, 0, len);
                    if (n == 10) { Expmath.SeriesReciprocal(f, o); }
                    else if (n == 11) { Expmath.SeriesExp(f, o); }
                    else { Expmath.SeriesLog(f, o); }
                    Add(act, o);
                }
                else
                {
                    double[] o = new double[len];
                    double[] f = Dbl(a, 0, len);
                    if (n == 10) { Expmath.SeriesReciprocal(f, o); }
                    else if (n == 11) { Expmath.SeriesExp(f, o); }
                    else { Expmath.SeriesLog(f, o); }
                    Add(act, o);
                }

                break;
            case 13:
                {
                    long[] rel = new long[len - 2];
                    uint it = f32
                        ? Expmath.Pslq(Flt(a, 2, len), l[0], (uint)l[1], rel)
                        : Expmath.Pslq(Dbl(a, 2, len), l[0], (uint)l[1], rel);
                    act.Add(D(it));
                    Add(act, rel);
                    break;
                }

            case 14:
                {
                    long[] c = new long[I(3)];
                    if (f32) { Expmath.FindPoly((float)a[0], l[1], (uint)l[2], c); }
                    else { Expmath.FindPoly(a[0], l[1], (uint)l[2], c); }
                    Add(act, c);
                    break;
                }

            case 15:
                {
                    long[] c = new long[len - 2];
                    if (f32) { Expmath.IdentifyLinear((float)a[0], Flt(a, 3, len), l[1], (uint)l[2], c); }
                    else { Expmath.IdentifyLinear(a[0], Dbl(a, 3, len), l[1], (uint)l[2], c); }
                    Add(act, c);
                    break;
                }

            case 16:
                {
                    ulong[] t = new ulong[I(1)];
                    SquareRoot r = Expmath.SqrtCf((ulong)l[0], t);
                    act.Add(Bits((long)r.A0));
                    act.Add(D(r.Period));
                    Add(act, t);
                    break;
                }

            case 17:
                Pair(act, Expmath.Pell((ulong)l[0]));
                break;
            case 18:
                {
                    long[] t = new long[I(3)];
                    Quadratic r = f32 ? Expmath.QuadraticCfF32(l[0], l[1], (ulong)l[2], t) : Expmath.QuadraticCf(l[0], l[1], (ulong)l[2], t);
                    act.Add(D(r.PrefixLength));
                    act.Add(D(r.PeriodLength));
                    Add(act, t);
                    break;
                }

            case 19:
                Pair(act, f32 ? Expmath.PellNegativeF32((ulong)l[0]) : Expmath.PellNegative((ulong)l[0]));
                break;
            case 20:
                Pair(act, f32 ? Expmath.PellNthF32((ulong)l[0], (uint)l[1]) : Expmath.PellNth((ulong)l[0], (uint)l[1]));
                break;
            case 21:
                {
                    ulong[] o = new ulong[2 * I(2)];
                    long count = f32 ? Expmath.PellGeneralF32((ulong)l[0], l[1], o) : Expmath.PellGeneral((ulong)l[0], l[1], o);
                    act.Add(D(count));
                    Add(act, o);
                    break;
                }

            case 22:
                Pair(act, f32
                    ? Expmath.PellGeneralNextF32((ulong)l[0], (ulong)l[1], (ulong)l[2])
                    : Expmath.PellGeneralNext((ulong)l[0], (ulong)l[1], (ulong)l[2]));
                break;
            case 23:
                {
                    Neighbors r = f32 ? Expmath.FareyNeighborsF32(l[0], (uint)l[1], (uint)l[2]) : Expmath.FareyNeighbors(l[0], (uint)l[1], (uint)l[2]);
                    act.Add(Bits(r.LeftNum));
                    act.Add(D(r.LeftDen));
                    act.Add(Bits(r.RightNum));
                    act.Add(D(r.RightDen));
                    break;
                }

            case 24:
                Frac(act, f32
                    ? Expmath.SimplestBetweenF32(l[0], (uint)l[1], l[2], (uint)l[3])
                    : Expmath.SimplestBetween(l[0], (uint)l[1], l[2], (uint)l[3]));
                break;
            case 25:
                Frac(act, f32 ? Expmath.BestRational((float)a[0], (uint)l[1]) : Expmath.BestRational(a[0], (uint)l[1]));
                break;
            case 26:
                Frac(act, f32 ? Expmath.RationalWithin((float)a[0], (float)a[1]) : Expmath.RationalWithin(a[0], a[1]));
                break;
            default:
                throw new InvalidOperationException("function " + n);
        }

        return act;
    }

    private static void Pair(List<string> act, PellSolution r)
    {
        act.Add(Bits((long)r.X));
        act.Add(Bits((long)r.Y));
    }

    private static void Frac(List<string> act, Rational r)
    {
        act.Add(Bits(r.P));
        act.Add(D(r.Q));
    }

    private static void ReplayRow(string line)
    {
        string[] c = line.Split('\t');
        int n = int.Parse(c[2], System.Globalization.CultureInfo.InvariantCulture);
        bool f32 = c[1] == "f32";
        string[] input = c[4] == "-" ? [] : c[4].Split(',');
        double[] a = new double[input.Length];
        long[] l = new long[input.Length];
        for (int j = 0; j < input.Length; j++)
        {
            long raw = unchecked((long)ulong.Parse(input[j], System.Globalization.NumberStyles.HexNumber,
                System.Globalization.CultureInfo.InvariantCulture));
            string kinds = InputKinds[n];
            if (kinds[Math.Min(j, kinds.Length - 1)] == 'i')
            {
                l[j] = raw;
                a[j] = raw;
            }
            else
            {
                a[j] = BitConverter.Int64BitsToDouble(raw);
                l[j] = double.IsFinite(a[j]) && Math.Abs(a[j]) < 9e18 ? (long)a[j] : 0;
            }
        }

        int status = int.Parse(c[6], System.Globalization.CultureInfo.InvariantCulture);
        try
        {
            string actual = string.Join(",", Call(n, f32, a, l));
            Require(status == 0, "expected an error: " + c[3]);
            string expected = c[5] == "-" ? string.Empty : c[5];
            Require(actual == expected, "bits differ at " + c[3] + "\n" + actual + "\n" + expected);
        }
        catch (ExpmathException e)
        {
            Require(status != 0, "unexpected " + e.Message + " at " + c[3]);
            Require((int)e.Kind == (status & 255), "kind at " + c[3]);
            int position = status >= 256 ? CPositions[n][(status >> 8) - 1] : -1;
            Require(e.Position == position, "position at " + c[3]);
            Require((e.Field.Length == 0 ? "-" : e.Field) == c[7], "field at " + c[3]);
            Require(e.Reason.Length > 0 && e.Message.Contains(e.Kind.ToString(), StringComparison.Ordinal), "message");
            Require(e.Set == 0 && e.Expected == 0 && e.Found == 0 && e.Index == 0
                && e.ExpectedValue == 0 && e.FoundValue == 0, "detail numbers at " + c[3]);
        }
    }

    /// <summary>Given the native fixture results, when replayed, then each row agrees bit for bit.</summary>
    private static void Replay(string path)
    {
        HashSet<int> covered = [];
        int count = 0;
        bool ended = false;
        foreach (string line in File.ReadLines(path))
        {
            Require(!ended, "row after END");
            if (line.StartsWith("END ", StringComparison.Ordinal))
            {
                Require(count == int.Parse(line[4..], System.Globalization.CultureInfo.InvariantCulture), "END count");
                ended = true;
            }
            else if (line.StartsWith("R\t", StringComparison.Ordinal))
            {
                ReplayRow(line);
                covered.Add(int.Parse(line.Split('\t')[2], System.Globalization.CultureInfo.InvariantCulture));
                count++;
            }
            else
            {
                Require(line.StartsWith("S\t", StringComparison.Ordinal), "unknown row");
            }
        }

        Require(ended && covered.Count == Names.Length, "incomplete replay");
        Console.WriteLine("  " + count + " rows");
    }

    /// <summary>Given input the library rejects, when called, then the exception names the kind and fields.</summary>
    private static void Errors()
    {
        ExpmathException e = Assert.Throws(() => Expmath.Constant(99));
        Require(e.Kind == ErrorKind.InvalidInput, "kind " + e.Kind);
        Require(e.Position == 0 && e.Reason.Length > 0 && e.Message.Contains("InvalidInput", StringComparison.Ordinal), e.Message);
        ExpmathException z = Assert.Throws(() => Expmath.Pell(0));
        Require(z.Kind != 0, "pell kind");
        ExpmathException p = Assert.Throws(() => Expmath.CfTerms(double.NaN, new long[4]));
        Require(p.Reason.Length > 0, "reason");
        Require(Expmath.Constant(0) > 3.14, "process still works");
    }

    /// <summary>Given four threads, when they call at once, then every result is right.</summary>
    private static void Threads()
    {
        Exception? failure = null;
        Thread[] threads = new Thread[4];
        for (int t = 0; t < threads.Length; t++)
        {
            threads[t] = new Thread(() =>
            {
                try
                {
                    for (int i = 0; i < 2000; i++)
                    {
                        long[] terms = new long[10];
                        Terms r = Expmath.CfTerms(Math.PI, terms);
                        Require(r.Count == 10 && terms[0] == 3 && terms[1] == 7 && terms[2] == 15, "terms");
                        PellSolution s = Expmath.Pell(61);
                        Require(s.X == 1766319049 && s.Y == 226153980, "pell");
                        Require(Assert.Throws(() => Expmath.Constant(-1)).Kind == ErrorKind.InvalidInput, "error");
                    }
                }
                catch (Exception e)
                {
                    failure = e;
                }
            });
            threads[t].Start();
        }

        foreach (Thread t in threads)
        {
            t.Join();
        }

        Require(failure is null, failure?.Message ?? string.Empty);
    }

    private static int LoaderChild()
    {
        try
        {
            Console.WriteLine(Expmath.Version());
            return 1;
        }
        catch (Exception e)
        {
            Console.WriteLine((e.InnerException ?? e).Message);
            return 0;
        }
    }

    /// <summary>Given a bad library path, when a call is made, then the message names the variable and the file.</summary>
    private static void Loader()
    {
        string? host = Environment.ProcessPath;
        string? self = Assembly.GetEntryAssembly()?.Location;
        Require(host is not null && self is not null, "no host");
        ProcessStartInfo info = new(host!) { RedirectStandardOutput = true };
        info.ArgumentList.Add(self!);
        info.ArgumentList.Add("--loader-check");
        info.Environment["RICEMATH_EXPMATH_LIB"] = "/nonexistent/none.so";
        using Process child = Process.Start(info)!;
        string text = child.StandardOutput.ReadToEnd();
        child.WaitForExit();
        Require(child.ExitCode == 0, "child ran the library: " + text);
        Require(text.Contains("RICEMATH_EXPMATH_LIB", StringComparison.Ordinal)
            && text.Contains("ricemath_expmath_capi", StringComparison.Ordinal), text);
    }
}

internal static class Assert
{
    public static ExpmathException Throws(Action call)
    {
        try
        {
            call();
        }
        catch (ExpmathException e)
        {
            return e;
        }

        throw new InvalidOperationException("no exception");
    }

    public static ExpmathException Throws<T>(Func<T> call) => Throws(() => { call(); });
}
