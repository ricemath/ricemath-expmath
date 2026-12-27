<?php

declare(strict_types=1);

namespace RiceMath\Expmath;

/**
 * Static calls over the C library. A method with the suffix F32 uses the 32-bit float form of the
 * C call. Output buffers are made inside the call and come back in the result object.
 */
final class Expmath
{
    private function __construct()
    {
    }

    private static function sfx(bool $f32): string
    {
        return $f32 ? '_f32' : '';
    }

    private static function ft(bool $f32): string
    {
        return $f32 ? 'float' : 'double';
    }

    public static function version(): string
    {
        return Native::ffi()->rm_expmath_version();
    }

    public static function errorKind(int $code): Kind
    {
        return Kind::tryFrom(Native::ffi()->rm_expmath_error_kind($code)) ?? Kind::UnknownError;
    }

    public static function errorKindName(int $code): string
    {
        return Native::ffi()->rm_expmath_error_kind_name($code);
    }

    public static function constant(int $c): float
    {
        return self::constantImpl($c, false);
    }

    public static function constantF32(int $c): float
    {
        return self::constantImpl($c, true);
    }

    private static function constantImpl(int $c, bool $f32): float
    {
        $out = Native::cell(self::ft($f32));
        Native::call('rm_expmath_constant' . self::sfx($f32), $c, $out);
        return $out[0];
    }

    public static function constantDd(int $c): DoubleDouble
    {
        $hi = Native::cell('double');
        $lo = Native::cell('double');
        Native::call('rm_expmath_constant_dd', $c, $hi, $lo);
        return new DoubleDouble($hi[0], $lo[0]);
    }

    public static function cfTerms(float $x, int $termsLen): Terms
    {
        return self::cfTermsImpl($x, $termsLen, false);
    }

    public static function cfTermsF32(float $x, int $termsLen): Terms
    {
        return self::cfTermsImpl($x, $termsLen, true);
    }

    private static function cfTermsImpl(float $x, int $termsLen, bool $f32): Terms
    {
        $t = Native::buffer('int64_t', $termsLen, 'terms');
        $n = Native::cell('size_t');
        $done = Native::cell('int32_t');
        Native::call('rm_expmath_cf_terms' . self::sfx($f32), $x, $t, $termsLen, $n, $done);
        return new Terms($n[0], $done[0] !== 0, Native::toList($t, $termsLen));
    }

    public static function convergents(array $terms, int $pLen, int $qLen): Convergents
    {
        $t = Native::buffer('int64_t', $terms, 'terms');
        $p = Native::buffer('int64_t', $pLen, 'p');
        $q = Native::buffer('int64_t', $qLen, 'q');
        Native::call('rm_expmath_convergents', $t, count($terms), $p, $pLen, $q, $qLen);
        return new Convergents(Native::toList($p, $pLen), Native::toList($q, $qLen));
    }

    public static function cfValue(array $terms): float
    {
        return self::cfValueImpl($terms, false);
    }

    public static function cfValueF32(array $terms): float
    {
        return self::cfValueImpl($terms, true);
    }

    private static function cfValueImpl(array $terms, bool $f32): float
    {
        $t = Native::buffer('int64_t', $terms, 'terms');
        $out = Native::cell(self::ft($f32));
        Native::call('rm_expmath_cf_value' . self::sfx($f32), $t, count($terms), $out);
        return $out[0];
    }

    public static function bestRational(float $x, int $maxDen): Rational
    {
        return self::bestRationalImpl($x, $maxDen, false);
    }

    public static function bestRationalF32(float $x, int $maxDen): Rational
    {
        return self::bestRationalImpl($x, $maxDen, true);
    }

    private static function bestRationalImpl(float $x, int $maxDen, bool $f32): Rational
    {
        $p = Native::cell('int64_t');
        $q = Native::cell('uint32_t');
        Native::call('rm_expmath_best_rational' . self::sfx($f32), $x, Native::u32($maxDen, 'max_den'), $p, $q);
        return new Rational($p[0], $q[0]);
    }

    public static function rationalWithin(float $x, float $tol): Rational
    {
        return self::rationalWithinImpl($x, $tol, false);
    }

    public static function rationalWithinF32(float $x, float $tol): Rational
    {
        return self::rationalWithinImpl($x, $tol, true);
    }

    private static function rationalWithinImpl(float $x, float $tol, bool $f32): Rational
    {
        $p = Native::cell('int64_t');
        $q = Native::cell('uint32_t');
        Native::call('rm_expmath_rational_within' . self::sfx($f32), $x, $tol, $p, $q);
        return new Rational($p[0], $q[0]);
    }

    public static function sqrtCf(int $n, int $termsLen): SquareRoot
    {
        $t = Native::buffer('uint64_t', $termsLen, 'terms');
        $a0 = Native::cell('uint64_t');
        $period = Native::cell('size_t');
        Native::call('rm_expmath_sqrt_cf', $n, $t, $termsLen, $a0, $period);
        return new SquareRoot($a0[0], $period[0], Native::toList($t, $termsLen));
    }

    public static function pell(int $n): Pell
    {
        $x = Native::cell('uint64_t');
        $y = Native::cell('uint64_t');
        Native::call('rm_expmath_pell', $n, $x, $y);
        return new Pell($x[0], $y[0]);
    }

    public static function pade(array $c, int $numLen, int $denLen, int $workLen): Pade
    {
        return self::padeImpl($c, $numLen, $denLen, $workLen, false);
    }

    public static function padeF32(array $c, int $numLen, int $denLen, int $workLen): Pade
    {
        return self::padeImpl($c, $numLen, $denLen, $workLen, true);
    }

    private static function padeImpl(array $c, int $numLen, int $denLen, int $workLen, bool $f32): Pade
    {
        $ft = self::ft($f32);
        $cc = Native::buffer($ft, $c, 'c');
        $num = Native::buffer($ft, $numLen, 'num');
        $den = Native::buffer($ft, $denLen, 'den');
        $work = Native::buffer($ft, $workLen, 'work');
        Native::call('rm_expmath_pade' . self::sfx($f32), $cc, count($c), $num, $numLen, $den, $denLen, $work, $workLen);
        return new Pade(Native::toList($num, $numLen), Native::toList($den, $denLen));
    }

    public static function padeEval(array $num, array $den, float $x): float
    {
        return self::padeEvalImpl($num, $den, $x, false);
    }

    public static function padeEvalF32(array $num, array $den, float $x): float
    {
        return self::padeEvalImpl($num, $den, $x, true);
    }

    private static function padeEvalImpl(array $num, array $den, float $x, bool $f32): float
    {
        $ft = self::ft($f32);
        $nn = Native::buffer($ft, $num, 'num');
        $dd = Native::buffer($ft, $den, 'den');
        $out = Native::cell($ft);
        Native::call('rm_expmath_pade_eval' . self::sfx($f32), $nn, count($num), $dd, count($den), $x, $out);
        return $out[0];
    }

    public static function pslq(array $x, int $maxCoeff, int $maxIter, int $relLen): Relation
    {
        return self::pslqImpl($x, $maxCoeff, $maxIter, $relLen, false);
    }

    public static function pslqF32(array $x, int $maxCoeff, int $maxIter, int $relLen): Relation
    {
        return self::pslqImpl($x, $maxCoeff, $maxIter, $relLen, true);
    }

    private static function pslqImpl(array $x, int $maxCoeff, int $maxIter, int $relLen, bool $f32): Relation
    {
        $xx = Native::buffer(self::ft($f32), $x, 'x');
        $rel = Native::buffer('int64_t', $relLen, 'rel');
        $out = Native::cell('uint32_t');
        Native::call('rm_expmath_pslq' . self::sfx($f32), $xx, count($x), $maxCoeff, Native::u32($maxIter, 'max_iter'), $rel, $relLen, $out);
        return new Relation($out[0], Native::toList($rel, $relLen));
    }

    public static function lllReduce(array $basis, int $dim): Reduction
    {
        $b = Native::buffer('int64_t', $basis, 'basis');
        $out = Native::cell('uint32_t');
        Native::call('rm_expmath_lll_reduce', $b, count($basis), $dim, $out);
        return new Reduction($out[0], Native::toList($b, count($basis)));
    }

    /** @return list<int> */
    public static function findPoly(float $x, int $maxCoeff, int $maxIter, int $coeffsLen): array
    {
        return self::findPolyImpl($x, $maxCoeff, $maxIter, $coeffsLen, false);
    }

    /** @return list<int> */
    public static function findPolyF32(float $x, int $maxCoeff, int $maxIter, int $coeffsLen): array
    {
        return self::findPolyImpl($x, $maxCoeff, $maxIter, $coeffsLen, true);
    }

    private static function findPolyImpl(float $x, int $maxCoeff, int $maxIter, int $coeffsLen, bool $f32): array
    {
        $c = Native::buffer('int64_t', $coeffsLen, 'coeffs');
        Native::call('rm_expmath_find_poly' . self::sfx($f32), $x, $maxCoeff, Native::u32($maxIter, 'max_iter'), $c, $coeffsLen);
        return Native::toList($c, $coeffsLen);
    }

    /** @return list<int> */
    public static function identifyLinear(float $x, array $basis, int $maxCoeff, int $maxIter, int $coeffsLen): array
    {
        return self::identifyLinearImpl($x, $basis, $maxCoeff, $maxIter, $coeffsLen, false);
    }

    /** @return list<int> */
    public static function identifyLinearF32(float $x, array $basis, int $maxCoeff, int $maxIter, int $coeffsLen): array
    {
        return self::identifyLinearImpl($x, $basis, $maxCoeff, $maxIter, $coeffsLen, true);
    }

    private static function identifyLinearImpl(float $x, array $basis, int $maxCoeff, int $maxIter, int $coeffsLen, bool $f32): array
    {
        $b = Native::buffer(self::ft($f32), $basis, 'basis');
        $c = Native::buffer('int64_t', $coeffsLen, 'coeffs');
        Native::call('rm_expmath_identify_linear' . self::sfx($f32), $x, $b, count($basis), $maxCoeff, Native::u32($maxIter, 'max_iter'), $c, $coeffsLen);
        return Native::toList($c, $coeffsLen);
    }

    /** @return list<float> */
    public static function seriesReciprocal(array $f, int $outLen): array
    {
        return self::seriesReciprocalImpl($f, $outLen, false);
    }

    /** @return list<float> */
    public static function seriesReciprocalF32(array $f, int $outLen): array
    {
        return self::seriesReciprocalImpl($f, $outLen, true);
    }

    private static function seriesReciprocalImpl(array $f, int $outLen, bool $f32): array
    {
        $ft = self::ft($f32);
        $ff = Native::buffer($ft, $f, 'f');
        $out = Native::buffer($ft, $outLen, 'out');
        Native::call('rm_expmath_series_reciprocal' . self::sfx($f32), $ff, count($f), $out, $outLen);
        return Native::toList($out, $outLen);
    }

    /** @return list<float> */
    public static function seriesExp(array $f, int $outLen): array
    {
        return self::seriesExpImpl($f, $outLen, false);
    }

    /** @return list<float> */
    public static function seriesExpF32(array $f, int $outLen): array
    {
        return self::seriesExpImpl($f, $outLen, true);
    }

    private static function seriesExpImpl(array $f, int $outLen, bool $f32): array
    {
        $ft = self::ft($f32);
        $ff = Native::buffer($ft, $f, 'f');
        $out = Native::buffer($ft, $outLen, 'out');
        Native::call('rm_expmath_series_exp' . self::sfx($f32), $ff, count($f), $out, $outLen);
        return Native::toList($out, $outLen);
    }

    /** @return list<float> */
    public static function seriesLog(array $f, int $outLen): array
    {
        return self::seriesLogImpl($f, $outLen, false);
    }

    /** @return list<float> */
    public static function seriesLogF32(array $f, int $outLen): array
    {
        return self::seriesLogImpl($f, $outLen, true);
    }

    private static function seriesLogImpl(array $f, int $outLen, bool $f32): array
    {
        $ft = self::ft($f32);
        $ff = Native::buffer($ft, $f, 'f');
        $out = Native::buffer($ft, $outLen, 'out');
        Native::call('rm_expmath_series_log' . self::sfx($f32), $ff, count($f), $out, $outLen);
        return Native::toList($out, $outLen);
    }

    public static function hermiteNormalForm(array $a, int $cols): Hermite
    {
        return self::hermiteNormalFormImpl($a, $cols, false);
    }

    public static function hermiteNormalFormF32(array $a, int $cols): Hermite
    {
        return self::hermiteNormalFormImpl($a, $cols, true);
    }

    private static function hermiteNormalFormImpl(array $a, int $cols, bool $f32): Hermite
    {
        $m = Native::buffer('int64_t', $a, 'a');
        $out = Native::cell('size_t');
        Native::call('rm_expmath_hermite_normal_form' . self::sfx($f32), $m, count($a), $cols, $out);
        return new Hermite($out[0], Native::toList($m, count($a)));
    }

    public static function smithNormalForm(array $a, int $cols, int $diagLen): Smith
    {
        return self::smithNormalFormImpl($a, $cols, $diagLen, false);
    }

    public static function smithNormalFormF32(array $a, int $cols, int $diagLen): Smith
    {
        return self::smithNormalFormImpl($a, $cols, $diagLen, true);
    }

    private static function smithNormalFormImpl(array $a, int $cols, int $diagLen, bool $f32): Smith
    {
        $m = Native::buffer('int64_t', $a, 'a');
        $diag = Native::buffer('int64_t', $diagLen, 'diag');
        $out = Native::cell('size_t');
        Native::call('rm_expmath_smith_normal_form' . self::sfx($f32), $m, count($a), $cols, $diag, $diagLen, $out);
        return new Smith($out[0], Native::toList($m, count($a)), Native::toList($diag, $diagLen));
    }

    public static function integerKernel(array $a, int $cols, int $kernelLen): Kernel
    {
        return self::integerKernelImpl($a, $cols, $kernelLen, false);
    }

    public static function integerKernelF32(array $a, int $cols, int $kernelLen): Kernel
    {
        return self::integerKernelImpl($a, $cols, $kernelLen, true);
    }

    private static function integerKernelImpl(array $a, int $cols, int $kernelLen, bool $f32): Kernel
    {
        $m = Native::buffer('int64_t', $a, 'a');
        $k = Native::buffer('int64_t', $kernelLen, 'kernel');
        $out = Native::cell('size_t');
        Native::call('rm_expmath_integer_kernel' . self::sfx($f32), $m, count($a), $cols, $k, $kernelLen, $out);
        return new Kernel($out[0], Native::toList($k, $kernelLen));
    }

    /** @return list<int> */
    public static function solveInteger(array $a, int $cols, array $b, int $xLen): array
    {
        return self::solveIntegerImpl($a, $cols, $b, $xLen, false);
    }

    /** @return list<int> */
    public static function solveIntegerF32(array $a, int $cols, array $b, int $xLen): array
    {
        return self::solveIntegerImpl($a, $cols, $b, $xLen, true);
    }

    private static function solveIntegerImpl(array $a, int $cols, array $b, int $xLen, bool $f32): array
    {
        $m = Native::buffer('int64_t', $a, 'a');
        $bb = Native::buffer('int64_t', $b, 'b');
        $x = Native::buffer('int64_t', $xLen, 'x');
        Native::call('rm_expmath_solve_integer' . self::sfx($f32), $m, count($a), $cols, $bb, count($b), $x, $xLen);
        return Native::toList($x, $xLen);
    }

    public static function pellNegative(int $n): Pell
    {
        return self::pellNegativeImpl($n, false);
    }

    public static function pellNegativeF32(int $n): Pell
    {
        return self::pellNegativeImpl($n, true);
    }

    private static function pellNegativeImpl(int $n, bool $f32): Pell
    {
        $x = Native::cell('uint64_t');
        $y = Native::cell('uint64_t');
        Native::call('rm_expmath_pell_negative' . self::sfx($f32), $n, $x, $y);
        return new Pell($x[0], $y[0]);
    }

    public static function pellNth(int $n, int $k): Pell
    {
        return self::pellNthImpl($n, $k, false);
    }

    public static function pellNthF32(int $n, int $k): Pell
    {
        return self::pellNthImpl($n, $k, true);
    }

    private static function pellNthImpl(int $n, int $k, bool $f32): Pell
    {
        $x = Native::cell('uint64_t');
        $y = Native::cell('uint64_t');
        Native::call('rm_expmath_pell_nth' . self::sfx($f32), $n, Native::u32($k, 'k'), $x, $y);
        return new Pell($x[0], $y[0]);
    }

    public static function pellGeneralNext(int $n, int $x, int $y): Pell
    {
        return self::pellGeneralNextImpl($n, $x, $y, false);
    }

    public static function pellGeneralNextF32(int $n, int $x, int $y): Pell
    {
        return self::pellGeneralNextImpl($n, $x, $y, true);
    }

    private static function pellGeneralNextImpl(int $n, int $x, int $y, bool $f32): Pell
    {
        $ox = Native::cell('uint64_t');
        $oy = Native::cell('uint64_t');
        Native::call('rm_expmath_pell_general_next' . self::sfx($f32), $n, $x, $y, $ox, $oy);
        return new Pell($ox[0], $oy[0]);
    }

    public static function simplestBetween(int $p1, int $q1, int $p2, int $q2): Rational
    {
        return self::simplestBetweenImpl($p1, $q1, $p2, $q2, false);
    }

    public static function simplestBetweenF32(int $p1, int $q1, int $p2, int $q2): Rational
    {
        return self::simplestBetweenImpl($p1, $q1, $p2, $q2, true);
    }

    private static function simplestBetweenImpl(int $p1, int $q1, int $p2, int $q2, bool $f32): Rational
    {
        $p = Native::cell('int64_t');
        $q = Native::cell('uint32_t');
        Native::call('rm_expmath_simplest_between' . self::sfx($f32), $p1, Native::u32($q1, 'q1'), $p2, Native::u32($q2, 'q2'), $p, $q);
        return new Rational($p[0], $q[0]);
    }

    public static function fareyNeighbors(int $p, int $q, int $n): Neighbors
    {
        return self::fareyNeighborsImpl($p, $q, $n, false);
    }

    public static function fareyNeighborsF32(int $p, int $q, int $n): Neighbors
    {
        return self::fareyNeighborsImpl($p, $q, $n, true);
    }

    private static function fareyNeighborsImpl(int $p, int $q, int $n, bool $f32): Neighbors
    {
        $ln = Native::cell('int64_t');
        $ld = Native::cell('uint32_t');
        $rn = Native::cell('int64_t');
        $rd = Native::cell('uint32_t');
        Native::call('rm_expmath_farey_neighbors' . self::sfx($f32), $p, Native::u32($q, 'q'), Native::u32($n, 'n'), $ln, $ld, $rn, $rd);
        return new Neighbors($ln[0], $ld[0], $rn[0], $rd[0]);
    }

    public static function quadraticCf(int $p, int $q, int $d, int $termsLen): Quadratic
    {
        return self::quadraticCfImpl($p, $q, $d, $termsLen, false);
    }

    public static function quadraticCfF32(int $p, int $q, int $d, int $termsLen): Quadratic
    {
        return self::quadraticCfImpl($p, $q, $d, $termsLen, true);
    }

    private static function quadraticCfImpl(int $p, int $q, int $d, int $termsLen, bool $f32): Quadratic
    {
        $t = Native::buffer('int64_t', $termsLen, 'terms');
        $k = Native::cell('size_t');
        $period = Native::cell('size_t');
        Native::call('rm_expmath_quadratic_cf' . self::sfx($f32), $p, $q, $d, $t, $termsLen, $k, $period);
        return new Quadratic($k[0], $period[0], Native::toList($t, $termsLen));
    }

    public static function pellGeneral(int $n, int $c, int $pairs): PellList
    {
        return self::pellGeneralImpl($n, $c, $pairs, false);
    }

    public static function pellGeneralF32(int $n, int $c, int $pairs): PellList
    {
        return self::pellGeneralImpl($n, $c, $pairs, true);
    }

    private static function pellGeneralImpl(int $n, int $c, int $pairs, bool $f32): PellList
    {
        $out = Native::buffer('uint64_t', 2 * Native::len($pairs, 'pairs'), 'out');
        $count = Native::cell('size_t');
        Native::call('rm_expmath_pell_general' . self::sfx($f32), $n, $c, $out, $pairs, $count);
        return new PellList($count[0], Native::toList($out, 2 * $pairs));
    }
}
