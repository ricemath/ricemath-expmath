<?php

declare(strict_types=1);

namespace RiceMath\Expmath;

/** Continued fraction terms. The first n entries of terms are valid. */
final readonly class Terms
{
    /** @param list<int> $terms */
    public function __construct(public int $n, public bool $complete, public array $terms)
    {
    }
}

/** Numerators and denominators of the convergents. */
final readonly class Convergents
{
    /**
     * @param list<int> $p
     * @param list<int> $q
     */
    public function __construct(public array $p, public array $q)
    {
    }
}

/** A fraction p/q. */
final readonly class Rational
{
    public function __construct(public int $p, public int $q)
    {
    }
}

/** The integer part and the period length of a square root. The terms hold one period. */
final readonly class SquareRoot
{
    /** @param list<int> $terms */
    public function __construct(public int $a0, public int $period, public array $terms)
    {
    }
}

/** A solution x, y of a Pell equation. Unsigned 64-bit values use the bits of an int. */
final readonly class Pell
{
    public function __construct(public int $x, public int $y)
    {
    }
}

/** Coefficients of a Pade approximant. */
final readonly class Pade
{
    /**
     * @param list<float> $num
     * @param list<float> $den
     */
    public function __construct(public array $num, public array $den)
    {
    }
}

/** An integer relation and the count of iterations. */
final readonly class Relation
{
    /** @param list<int> $rel */
    public function __construct(public int $iterations, public array $rel)
    {
    }
}

/** A reduced basis and the count of swaps. */
final readonly class Reduction
{
    /** @param list<int> $basis */
    public function __construct(public int $swaps, public array $basis)
    {
    }
}

/** A matrix after the Hermite step, and its rank count. */
final readonly class Hermite
{
    /** @param list<int> $a */
    public function __construct(public int $count, public array $a)
    {
    }
}

/** A matrix after the Smith step, with the diagonal and its count. */
final readonly class Smith
{
    /**
     * @param list<int> $a
     * @param list<int> $diag
     */
    public function __construct(public int $count, public array $a, public array $diag)
    {
    }
}

/** A kernel basis and the count of vectors. */
final readonly class Kernel
{
    /** @param list<int> $kernel */
    public function __construct(public int $count, public array $kernel)
    {
    }
}

/** A quadratic irrational expansion: prefix length k, period length and terms. */
final readonly class Quadratic
{
    /** @param list<int> $terms */
    public function __construct(public int $k, public int $period, public array $terms)
    {
    }
}

/** Pairs x, y of a general Pell equation, in one list, and the full count. */
final readonly class PellList
{
    /** @param list<int> $out */
    public function __construct(public int $count, public array $out)
    {
    }
}

/** The two neighbours of a fraction in a Farey sequence. */
final readonly class Neighbors
{
    public function __construct(
        public int $leftNum,
        public int $leftDen,
        public int $rightNum,
        public int $rightDen,
    ) {
    }
}

/** A constant as the sum of two doubles. */
final readonly class DoubleDouble
{
    public function __construct(public float $hi, public float $lo)
    {
    }
}
