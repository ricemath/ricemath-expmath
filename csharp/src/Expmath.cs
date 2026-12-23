using System.Runtime.InteropServices;

namespace RiceMath.Expmath;

/// <summary>Continued fraction terms and whether they are all of the expansion.</summary>
public readonly record struct Terms(long Count, bool Complete);

/// <summary>A fraction P / Q.</summary>
public readonly record struct Rational(long P, uint Q);

/// <summary>The integer part and the period length of a square root.</summary>
public readonly record struct SquareRoot(ulong A0, long Period);

/// <summary>A solution X, Y of a Pell equation.</summary>
public readonly record struct Pell(ulong X, ulong Y);

/// <summary>The prefix length and the period length of a quadratic irrational.</summary>
public readonly record struct Quadratic(long PrefixLength, long PeriodLength);

/// <summary>The two Farey neighbours of a fraction.</summary>
public readonly record struct Neighbors(long LeftNum, uint LeftDen, long RightNum, uint RightDen);

/// <summary>A number as the sum of two doubles, Hi + Lo.</summary>
public readonly record struct DoubleDouble(double Hi, double Lo);

/// <summary>The functions of the library.</summary>
public static class Expmath
{
    private static class Empty<T>
    {
        internal static T Value = default!;
    }

    private static ref T Out<T>(Span<T> s)
    {
        return ref (s.IsEmpty ? ref Empty<T>.Value : ref MemoryMarshal.GetReference(s));
    }

    private static ref readonly T In<T>(ReadOnlySpan<T> s)
    {
        return ref (s.IsEmpty ? ref Empty<T>.Value : ref MemoryMarshal.GetReference(s));
    }

    private static nuint Len<T>(Span<T> s) => (nuint)s.Length;

    private static nuint Len<T>(ReadOnlySpan<T> s) => (nuint)s.Length;

    private static void Check(int status, in Detail d)
    {
        if (status == 0)
        {
            return;
        }

        int kind = Native.ErrorKind(status);
        ErrorKind known = kind is >= 1 and <= 5 ? (ErrorKind)kind : ErrorKind.UnknownError;
        int position = status >= 256 ? (status >> 8) - 1 : -1;
        ReadOnlySpan<byte> field = System.Runtime.InteropServices.MemoryMarshal.CreateReadOnlySpan(
            in System.Runtime.CompilerServices.Unsafe.As<Field32, byte>(ref System.Runtime.CompilerServices.Unsafe.AsRef(in d.Field)), 32);
        ReadOnlySpan<byte> reason = System.Runtime.InteropServices.MemoryMarshal.CreateReadOnlySpan(
            in System.Runtime.CompilerServices.Unsafe.As<Reason128, byte>(ref System.Runtime.CompilerServices.Unsafe.AsRef(in d.Reason)), 128);
        throw new ExpmathException(known, position, d.Set, d.Expected, d.Found, d.Index, d.ExpectedValue,
            d.FoundValue, ExpmathException.Text(field), ExpmathException.Text(reason));
    }

    /// <summary>Return the version of the C library.</summary>
    public static string Version() => Marshal.PtrToStringUTF8(Native.VersionPointer()) ?? string.Empty;

    // Constants. Codes: PI 0, E 1, LN2 2, LN10 3, SQRT2 4, SQRT3 5, GOLDEN_RATIO 6, EULER_GAMMA 7,
    // CATALAN 8, ZETA3 9, KHINCHIN 10, GLAISHER 11.

    /// <summary>Return a mathematical constant by its code (0 for pi, 1 for e, up to 11).</summary>
    public static double Constant(int code)
    {
        Detail d = default;
        Check(Native.Constant(code, out double v, ref d), in d);
        return v;
    }

    /// <summary>Return a mathematical constant as a float.</summary>
    public static float ConstantF32(int code)
    {
        Detail d = default;
        Check(Native.ConstantF32(code, out float v, ref d), in d);
        return v;
    }

    /// <summary>Return a constant as a double-double: Hi + Lo.</summary>
    public static DoubleDouble ConstantDd(int code)
    {
        Detail d = default;
        Check(Native.ConstantDd(code, out double hi, out double lo, ref d), in d);
        return new DoubleDouble(hi, lo);
    }

    /// <summary>Expand a number into continued fraction terms; at most terms.Length are written.</summary>
    public static Terms CfTerms(double x, Span<long> terms)
    {
        Detail d = default;
        Check(Native.CfTerms(x, ref Out(terms), Len(terms), out nuint n, out int c, ref d), in d);
        return new Terms((long)n, c != 0);
    }

    /// <summary>Expand a float into continued fraction terms.</summary>
    public static Terms CfTerms(float x, Span<long> terms)
    {
        Detail d = default;
        Check(Native.CfTermsF32(x, ref Out(terms), Len(terms), out nuint n, out int c, ref d), in d);
        return new Terms((long)n, c != 0);
    }

    /// <summary>Compute the integer convergents p / q of the terms.</summary>
    public static void Convergents(ReadOnlySpan<long> terms, Span<long> p, Span<long> q)
    {
        Detail d = default;
        Check(Native.Convergents(in In(terms), Len(terms), ref Out(p), Len(p), ref Out(q), Len(q), ref d), in d);
    }

    /// <summary>Evaluate continued fraction terms.</summary>
    public static double CfValue(ReadOnlySpan<long> terms)
    {
        Detail d = default;
        Check(Native.CfValue(in In(terms), Len(terms), out double v, ref d), in d);
        return v;
    }

    /// <summary>Evaluate continued fraction terms as a float.</summary>
    public static float CfValueF32(ReadOnlySpan<long> terms)
    {
        Detail d = default;
        Check(Native.CfValueF32(in In(terms), Len(terms), out float v, ref d), in d);
        return v;
    }

    /// <summary>Return the nearest fraction whose denominator is at most maxDen.</summary>
    public static Rational BestRational(double x, uint maxDen)
    {
        Detail d = default;
        Check(Native.BestRational(x, maxDen, out long p, out uint q, ref d), in d);
        return new Rational(p, q);
    }

    /// <summary>Return the nearest fraction whose denominator is at most maxDen.</summary>
    public static Rational BestRational(float x, uint maxDen)
    {
        Detail d = default;
        Check(Native.BestRationalF32(x, maxDen, out long p, out uint q, ref d), in d);
        return new Rational(p, q);
    }

    /// <summary>Return the fraction of smallest denominator within tol of x.</summary>
    public static Rational RationalWithin(double x, double tol)
    {
        Detail d = default;
        Check(Native.RationalWithin(x, tol, out long p, out uint q, ref d), in d);
        return new Rational(p, q);
    }

    /// <summary>Return the fraction of smallest denominator within tol of x.</summary>
    public static Rational RationalWithin(float x, float tol)
    {
        Detail d = default;
        Check(Native.RationalWithinF32(x, tol, out long p, out uint q, ref d), in d);
        return new Rational(p, q);
    }

    /// <summary>Return the integer part and the period length of the square root of n; terms gets one period.</summary>
    public static SquareRoot SqrtCf(ulong n, Span<ulong> terms)
    {
        Detail d = default;
        Check(Native.SqrtCf(n, ref Out(terms), Len(terms), out ulong a0, out nuint period, ref d), in d);
        return new SquareRoot(a0, (long)period);
    }

    /// <summary>Return the fundamental positive solution of x^2 - n y^2 = 1.</summary>
    public static Pell Pell(ulong n)
    {
        Detail d = default;
        Check(Native.Pell(n, out ulong x, out ulong y, ref d), in d);
        return new Pell(x, y);
    }

    /// <summary>Return the fundamental solution of x^2 - n y^2 = -1.</summary>
    public static Pell PellNegative(ulong n)
    {
        Detail d = default;
        Check(Native.PellNegative(n, out ulong x, out ulong y, ref d), in d);
        return new Pell(x, y);
    }

    /// <summary>Return the fundamental solution of x^2 - n y^2 = -1 (the f32 entry point).</summary>
    public static Pell PellNegativeF32(ulong n)
    {
        Detail d = default;
        Check(Native.PellNegativeF32(n, out ulong x, out ulong y, ref d), in d);
        return new Pell(x, y);
    }

    /// <summary>Return the k-th solution of x^2 - n y^2 = 1.</summary>
    public static Pell PellNth(ulong n, uint k)
    {
        Detail d = default;
        Check(Native.PellNth(n, k, out ulong x, out ulong y, ref d), in d);
        return new Pell(x, y);
    }

    /// <summary>Return the k-th solution of x^2 - n y^2 = 1 (the f32 entry point).</summary>
    public static Pell PellNthF32(ulong n, uint k)
    {
        Detail d = default;
        Check(Native.PellNthF32(n, k, out ulong x, out ulong y, ref d), in d);
        return new Pell(x, y);
    }

    /// <summary>Return the solution that follows (x, y) of a Pell equation.</summary>
    public static Pell PellGeneralNext(ulong n, ulong x, ulong y)
    {
        Detail d = default;
        Check(Native.PellGeneralNext(n, x, y, out ulong ox, out ulong oy, ref d), in d);
        return new Pell(ox, oy);
    }

    /// <summary>Return the solution that follows (x, y) of a Pell equation (the f32 entry point).</summary>
    public static Pell PellGeneralNextF32(ulong n, ulong x, ulong y)
    {
        Detail d = default;
        Check(Native.PellGeneralNextF32(n, x, y, out ulong ox, out ulong oy, ref d), in d);
        return new Pell(ox, oy);
    }

    /// <summary>Write interleaved x, y pairs of x^2 - n y^2 = c; the buffer length counts pairs twice. Return the full count of pairs.</summary>
    public static long PellGeneral(ulong n, long c, Span<ulong> output)
    {
        Detail d = default;
        Check(Native.PellGeneral(n, c, ref Out(output), Len(output) / 2, out nuint count, ref d), in d);
        return (long)count;
    }

    /// <summary>Write interleaved x, y pairs (the f32 entry point).</summary>
    public static long PellGeneralF32(ulong n, long c, Span<ulong> output)
    {
        Detail d = default;
        Check(Native.PellGeneralF32(n, c, ref Out(output), Len(output) / 2, out nuint count, ref d), in d);
        return (long)count;
    }

    /// <summary>Build a Pade approximant of the series c with denominator constant term one.</summary>
    public static void Pade(ReadOnlySpan<double> c, Span<double> num, Span<double> den, Span<double> work)
    {
        Detail d = default;
        Check(Native.Pade(in In(c), Len(c), ref Out(num), Len(num), ref Out(den), Len(den), ref Out(work), Len(work), ref d), in d);
    }

    /// <summary>Build a Pade approximant of the series c with denominator constant term one.</summary>
    public static void Pade(ReadOnlySpan<float> c, Span<float> num, Span<float> den, Span<float> work)
    {
        Detail d = default;
        Check(Native.PadeF32(in In(c), Len(c), ref Out(num), Len(num), ref Out(den), Len(den), ref Out(work), Len(work), ref d), in d);
    }

    /// <summary>Evaluate the rational function num / den at x.</summary>
    public static double PadeEval(ReadOnlySpan<double> num, ReadOnlySpan<double> den, double x)
    {
        Detail d = default;
        Check(Native.PadeEval(in In(num), Len(num), in In(den), Len(den), x, out double v, ref d), in d);
        return v;
    }

    /// <summary>Evaluate the rational function num / den at x.</summary>
    public static float PadeEval(ReadOnlySpan<float> num, ReadOnlySpan<float> den, float x)
    {
        Detail d = default;
        Check(Native.PadeEvalF32(in In(num), Len(num), in In(den), Len(den), x, out float v, ref d), in d);
        return v;
    }

    /// <summary>Find an integer relation of x; return the iteration count.</summary>
    public static uint Pslq(ReadOnlySpan<double> x, long maxCoeff, uint maxIter, Span<long> rel)
    {
        Detail d = default;
        Check(Native.Pslq(in In(x), Len(x), maxCoeff, maxIter, ref Out(rel), Len(rel), out uint n, ref d), in d);
        return n;
    }

    /// <summary>Find an integer relation of x; return the iteration count.</summary>
    public static uint Pslq(ReadOnlySpan<float> x, long maxCoeff, uint maxIter, Span<long> rel)
    {
        Detail d = default;
        Check(Native.PslqF32(in In(x), Len(x), maxCoeff, maxIter, ref Out(rel), Len(rel), out uint n, ref d), in d);
        return n;
    }

    /// <summary>Reduce an integer basis of dim columns in place; return the swap count.</summary>
    public static uint LllReduce(Span<long> basis, long dim)
    {
        Detail d = default;
        Check(Native.LllReduce(ref Out(basis), Len(basis), (nuint)dim, out uint n, ref d), in d);
        return n;
    }

    /// <summary>Find an integer polynomial that has x as a root.</summary>
    public static void FindPoly(double x, long maxCoeff, uint maxIter, Span<long> coeffs)
    {
        Detail d = default;
        Check(Native.FindPoly(x, maxCoeff, maxIter, ref Out(coeffs), Len(coeffs), ref d), in d);
    }

    /// <summary>Find an integer polynomial that has x as a root.</summary>
    public static void FindPoly(float x, long maxCoeff, uint maxIter, Span<long> coeffs)
    {
        Detail d = default;
        Check(Native.FindPolyF32(x, maxCoeff, maxIter, ref Out(coeffs), Len(coeffs), ref d), in d);
    }

    /// <summary>Find an integer relation between x and the basis.</summary>
    public static void IdentifyLinear(double x, ReadOnlySpan<double> basis, long maxCoeff, uint maxIter, Span<long> coeffs)
    {
        Detail d = default;
        Check(Native.IdentifyLinear(x, in In(basis), Len(basis), maxCoeff, maxIter, ref Out(coeffs), Len(coeffs), ref d), in d);
    }

    /// <summary>Find an integer relation between x and the basis.</summary>
    public static void IdentifyLinear(float x, ReadOnlySpan<float> basis, long maxCoeff, uint maxIter, Span<long> coeffs)
    {
        Detail d = default;
        Check(Native.IdentifyLinearF32(x, in In(basis), Len(basis), maxCoeff, maxIter, ref Out(coeffs), Len(coeffs), ref d), in d);
    }

    /// <summary>Compute the series coefficients of 1 / f, cut to output.Length terms.</summary>
    public static void SeriesReciprocal(ReadOnlySpan<double> f, Span<double> output)
    {
        Detail d = default;
        Check(Native.SeriesReciprocal(in In(f), Len(f), ref Out(output), Len(output), ref d), in d);
    }

    /// <summary>Compute the series coefficients of 1 / f, cut to output.Length terms.</summary>
    public static void SeriesReciprocal(ReadOnlySpan<float> f, Span<float> output)
    {
        Detail d = default;
        Check(Native.SeriesReciprocalF32(in In(f), Len(f), ref Out(output), Len(output), ref d), in d);
    }

    /// <summary>Compute the series coefficients of exp(f), cut to output.Length terms.</summary>
    public static void SeriesExp(ReadOnlySpan<double> f, Span<double> output)
    {
        Detail d = default;
        Check(Native.SeriesExp(in In(f), Len(f), ref Out(output), Len(output), ref d), in d);
    }

    /// <summary>Compute the series coefficients of exp(f), cut to output.Length terms.</summary>
    public static void SeriesExp(ReadOnlySpan<float> f, Span<float> output)
    {
        Detail d = default;
        Check(Native.SeriesExpF32(in In(f), Len(f), ref Out(output), Len(output), ref d), in d);
    }

    /// <summary>Compute the series coefficients of log(f), cut to output.Length terms.</summary>
    public static void SeriesLog(ReadOnlySpan<double> f, Span<double> output)
    {
        Detail d = default;
        Check(Native.SeriesLog(in In(f), Len(f), ref Out(output), Len(output), ref d), in d);
    }

    /// <summary>Compute the series coefficients of log(f), cut to output.Length terms.</summary>
    public static void SeriesLog(ReadOnlySpan<float> f, Span<float> output)
    {
        Detail d = default;
        Check(Native.SeriesLogF32(in In(f), Len(f), ref Out(output), Len(output), ref d), in d);
    }

    /// <summary>Reduce an integer matrix with cols columns to Hermite normal form in place; return the rank.</summary>
    public static long HermiteNormalForm(Span<long> a, long cols)
    {
        Detail d = default;
        Check(Native.HermiteNormalForm(ref Out(a), Len(a), (nuint)cols, out nuint n, ref d), in d);
        return (long)n;
    }

    /// <summary>Reduce an integer matrix to Hermite normal form in place (the f32 entry point).</summary>
    public static long HermiteNormalFormF32(Span<long> a, long cols)
    {
        Detail d = default;
        Check(Native.HermiteNormalFormF32(ref Out(a), Len(a), (nuint)cols, out nuint n, ref d), in d);
        return (long)n;
    }

    /// <summary>Reduce an integer matrix to Smith normal form in place; diag gets the diagonal. Return the rank.</summary>
    public static long SmithNormalForm(Span<long> a, long cols, Span<long> diag)
    {
        Detail d = default;
        Check(Native.SmithNormalForm(ref Out(a), Len(a), (nuint)cols, ref Out(diag), Len(diag), out nuint n, ref d), in d);
        return (long)n;
    }

    /// <summary>Reduce an integer matrix to Smith normal form in place (the f32 entry point).</summary>
    public static long SmithNormalFormF32(Span<long> a, long cols, Span<long> diag)
    {
        Detail d = default;
        Check(Native.SmithNormalFormF32(ref Out(a), Len(a), (nuint)cols, ref Out(diag), Len(diag), out nuint n, ref d), in d);
        return (long)n;
    }

    /// <summary>Write an integer kernel basis of the matrix a; return the kernel size.</summary>
    public static long IntegerKernel(ReadOnlySpan<long> a, long cols, Span<long> kernel)
    {
        Detail d = default;
        Check(Native.IntegerKernel(in In(a), Len(a), (nuint)cols, ref Out(kernel), Len(kernel), out nuint n, ref d), in d);
        return (long)n;
    }

    /// <summary>Write an integer kernel basis of the matrix a (the f32 entry point).</summary>
    public static long IntegerKernelF32(ReadOnlySpan<long> a, long cols, Span<long> kernel)
    {
        Detail d = default;
        Check(Native.IntegerKernelF32(in In(a), Len(a), (nuint)cols, ref Out(kernel), Len(kernel), out nuint n, ref d), in d);
        return (long)n;
    }

    /// <summary>Solve a x = b over the integers.</summary>
    public static void SolveInteger(ReadOnlySpan<long> a, long cols, ReadOnlySpan<long> b, Span<long> x)
    {
        Detail d = default;
        Check(Native.SolveInteger(in In(a), Len(a), (nuint)cols, in In(b), Len(b), ref Out(x), Len(x), ref d), in d);
    }

    /// <summary>Solve a x = b over the integers (the f32 entry point).</summary>
    public static void SolveIntegerF32(ReadOnlySpan<long> a, long cols, ReadOnlySpan<long> b, Span<long> x)
    {
        Detail d = default;
        Check(Native.SolveIntegerF32(in In(a), Len(a), (nuint)cols, in In(b), Len(b), ref Out(x), Len(x), ref d), in d);
    }

    /// <summary>Return the fraction of smallest denominator between p1 / q1 and p2 / q2.</summary>
    public static Rational SimplestBetween(long p1, uint q1, long p2, uint q2)
    {
        Detail d = default;
        Check(Native.SimplestBetween(p1, q1, p2, q2, out long p, out uint q, ref d), in d);
        return new Rational(p, q);
    }

    /// <summary>Return the fraction of smallest denominator between two fractions (the f32 entry point).</summary>
    public static Rational SimplestBetweenF32(long p1, uint q1, long p2, uint q2)
    {
        Detail d = default;
        Check(Native.SimplestBetweenF32(p1, q1, p2, q2, out long p, out uint q, ref d), in d);
        return new Rational(p, q);
    }

    /// <summary>Return the neighbours of p / q in the Farey sequence of order n.</summary>
    public static Neighbors FareyNeighbors(long p, uint q, uint n)
    {
        Detail d = default;
        Check(Native.FareyNeighbors(p, q, n, out long ln, out uint ld, out long rn, out uint rd, ref d), in d);
        return new Neighbors(ln, ld, rn, rd);
    }

    /// <summary>Return the neighbours of p / q in the Farey sequence (the f32 entry point).</summary>
    public static Neighbors FareyNeighborsF32(long p, uint q, uint n)
    {
        Detail d = default;
        Check(Native.FareyNeighborsF32(p, q, n, out long ln, out uint ld, out long rn, out uint rd, ref d), in d);
        return new Neighbors(ln, ld, rn, rd);
    }

    /// <summary>Expand (p + sqrt(d)) / q into terms; return the prefix and period lengths.</summary>
    public static Quadratic QuadraticCf(long p, long q, ulong d, Span<long> terms)
    {
        Detail detail = default;
        Check(Native.QuadraticCf(p, q, d, ref Out(terms), Len(terms), out nuint k, out nuint period, ref detail), in detail);
        return new Quadratic((long)k, (long)period);
    }

    /// <summary>Expand a quadratic irrational (the f32 entry point).</summary>
    public static Quadratic QuadraticCfF32(long p, long q, ulong d, Span<long> terms)
    {
        Detail detail = default;
        Check(Native.QuadraticCfF32(p, q, d, ref Out(terms), Len(terms), out nuint k, out nuint period, ref detail), in detail);
        return new Quadratic((long)k, (long)period);
    }
}
