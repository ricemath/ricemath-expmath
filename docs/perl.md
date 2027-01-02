# Math::RiceMath::Expmath, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-expmath/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-expmath/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-expmath/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-expmath/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-expmath/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-expmath/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-expmath/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-expmath/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-expmath/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-expmath/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-expmath/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-expmath/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-expmath/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-expmath/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-expmath/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-expmath/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-expmath/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-expmath/blob/main/blood/README.md)

`ricemath-expmath` is a library of tools for number puzzles. You give it a number, and it helps you find a simple pattern in it. For example, it can turn 3.14159 into the fraction 355/113. It can also find a formula for a number that you measured or computed. A student, an engineer or a hobby mathematician can use it. A program calls the functions. Each function gives an exact whole-number answer when it can. It never needs anything else to run. Example: you have the number 1.41421356. You call `find_poly`, and it answers "x times x minus 2 is zero". That tells you the number is the square root of 2.

In Perl, the module is `Math::RiceMath::Expmath`. It is pure Perl: it needs no compiler and no native library. Each function in this page has a section with its call, inputs, result, errors and an example.

## Install

Install the module from CPAN with `cpanm`:

```sh
cpanm Math::RiceMath::Expmath
```

The CPAN page is at https://metacpan.org/pod/Math::RiceMath::Expmath.

To build it from source, use the `perl/` folder of this repository. Build it from a checkout:

```sh
git clone https://github.com/ricemath/ricemath-expmath.git
cd ricemath-expmath/perl
perl Makefile.PL
make test
```

- Perl version: 5.20 or later. The module needs only the Perl core (`Math::BigInt` does the whole-number work).
- Platforms: any platform that has Perl.
- To use the module without an install, put the library folder on the include path: `perl -Iricemath-expmath/perl/lib your_script.pl`.
- Import line (a function is exported when you ask for it):

```
use Math::RiceMath::Expmath qw(best_rational pell);
```

## Quick start

A program that gets a result:

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(best_rational);

my ( $p, $q ) = best_rational( 0.75, 100 );
print "best_rational(0.75, 100) = $p/$q\n";
```

```text
best_rational(0.75, 100) = 3/4
```

A program that shows an error. A perfect square has no Pell solution, so `pell(49)` throws:

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(pell);

my $ok  = eval { pell(49); 1 };
my $err = $@;
if ( !$ok && ref $err && $err->isa('Math::RiceMath::Expmath::Error') ) {
    print 'error: ', $err->kind, ' ', $err->name, ' - ', $err->reason, "\n";
}
```

```text
error: InvalidInput n - must not be a perfect square
```

## Functions

Not in this language: constant

The scalar constant function is not exported. `constant_dd` returns a constant as two
components; keep both to retain the extra precision.

Output lists are array references. You make them with the size that the function needs, for example `my @terms = (0) x 4;`, and the function writes into them. A function that returns a list gives it in list context.
Each name links to its section.

| Function | What it does |
|---|---|
| [`constant_dd`](#constant_dd) | Returns a constant as high and low double-precision components. |
| [`cf_terms`](#cfterms) | Writes a number as a continued fraction, a list of whole numbers. |
| [`convergents`](#convergents) | Turns a list of continued-fraction terms into the simple fractions that they give. |
| [`cf_value`](#cfvalue) | Gives the number that a list of continued-fraction terms stands for. |
| [`best_rational`](#bestrational) | Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. |
| [`rational_within`](#rationalwithin) | Finds the fraction with the smallest bottom number that is still close enough to a number. |
| [`farey_neighbors`](#fareyneighbors) | Finds the two fractions that stand next to a fraction in the Farey list. |
| [`simplest_between`](#simplestbetween) | Finds the fraction with the smallest denominator that lies strictly between two fractions. |
| [`sqrt_cf`](#sqrtcf) | Gives the continued fraction of the square root of a whole number. |
| [`pell`](#pell) | Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. |
| [`quadratic_cf`](#quadraticcf) | Gives the continued fraction of (p + the square root of d) divided by q. |
| [`pell_negative`](#pellnegative) | Solves the negative Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to -1. |
| [`pell_nth`](#pellnth) | Gives the k-th solution of the Pell equation, counted from the smallest. |
| [`pell_general`](#pellgeneral) | Lists the basic whole-number solutions of x times x minus n times y times y equal to c, for a small c. |
| [`pell_general_next`](#pellgeneralnext) | Gives the next solution of a Pell equation from a known solution. |
| [`pade`](#pade) | Turns the first terms of a power series into a fraction of two short polynomials. |
| [`pade_eval`](#padeeval) | Gives the value of a fraction of two polynomials at one point. |
| [`series_reciprocal`](#seriesreciprocal) | Gives the power series of one divided by a power series. |
| [`series_exp`](#seriesexp) | Gives the power series of the exponential of a power series. |
| [`series_log`](#serieslog) | Gives the power series of the natural logarithm of a power series. |
| [`pslq`](#pslq) | Looks for whole numbers that combine a list of numbers into zero. |
| [`lll_reduce`](#lllreduce) | Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. |
| [`hermite_normal_form`](#hermitenormalform) | Turns a whole-number matrix into its row Hermite form, a standard stair-step form. |
| [`smith_normal_form`](#smithnormalform) | Finds the Smith form of a whole-number matrix: a list of factors where each one divides the next. |
| [`integer_kernel`](#integerkernel) | Finds whole-number vectors that a matrix sends to zero. |
| [`solve_integer`](#solveinteger) | Finds a whole-number solution of A x = b. |
| [`find_poly`](#findpoly) | Looks for a polynomial with whole-number factors that has your number as a root. |
| [`identify_linear`](#identifylinear) | Looks for a simple rule that ties your number to known numbers, such as pi. |

PSLQ and recognition give candidates, not proofs.

### `constant_dd`

**In plain words:** Gives a well-known constant with about twice the digits of an `f64`. Use it when one `f64` does not hold enough digits.

Import `constant_dd` from `Math::RiceMath::Expmath` and call
`my ($hi, $lo) = constant_dd($c)` in list context. Integer codes 0 through 11 select
Pi, E, Ln2, Ln10, Sqrt2, Sqrt3, GoldenRatio, EulerGamma, Catalan, Zeta3, Khinchin
and Glaisher, in that order. The result is two double-precision numbers whose exact
sum represents about 106 bits. Adding them into a single Perl number rounds to
one double. An invalid code raises `InvalidInput` with argument name `c`.

### `cf_terms`

- **In plain words:** Writes a number as a continued fraction, a list of whole numbers. Use it when you want to see the best simple fractions hidden in a number. It reads the exact value that the computer stores, not the decimal that you typed.
- **Call:** `my ($n, $complete) = cf_terms($x, \@terms);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(cf_terms);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | The number to expand. | Finite. 0, or from 2^-62 up to (not including) 2^62 in size. |
  | `terms` | array ref | none | Output list that the function fills. | At least 1 entry. |

- **Result:** A list `(n, complete)`: the count of terms written, and a true value if the list holds the whole expansion.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `x` is not finite.
  - `terms` is empty.
  - `x` is not 0 and is outside the allowed size.
  - A term does not fit in a 64-bit whole number.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(cf_terms);
my @terms = (0) x 8;
my ( $n, $complete ) = cf_terms( 0.75, \@terms );
say "n=$n complete=$complete terms=@terms[0 .. $n - 1]";
```

```text
n=3 complete=1 terms=0 1 3
```

- **Method:** It takes the exact binary fraction of `x` and applies the Euclid division steps.

### `convergents`

- **In plain words:** Turns a list of continued-fraction terms into the simple fractions that they give. Use it when you want the numerators and denominators as exact whole numbers.
- **Call:** `convergents(\@terms, \@p, \@q);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(convergents);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `terms` | array ref | none | The continued-fraction terms. | At least 1 entry. After the first, each term is 1 or more. |
  | `p` | array ref | none | Output list for the numerators. | Same length as `terms`. |
  | `q` | array ref | none | Output list for the denominators. | Same length as `terms`. |

- **Result:** Nothing. The lists `p` and `q` hold the fractions p/q.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `terms` is empty, or a term after the first is below 1.
  - `p` or `q` has the wrong length.
  - A number does not fit in a 64-bit whole number.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(convergents);
my @p = (0) x 4;
my @q = (0) x 4;
convergents( [ 3, 7, 15, 1 ], \@p, \@q );
say "p=@p q=@q";
```

```text
p=3 22 333 355 q=1 7 106 113
```

- **Method:** Each new numerator and denominator is the term times the last one, plus the one before.

### `cf_value`

- **In plain words:** Gives the number that a list of continued-fraction terms stands for. Use it to go back from the terms to a normal number.
- **Call:** `my $value = cf_value(\@terms);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(cf_value);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `terms` | array ref | none | The continued-fraction terms. | At least 1 entry. After the first, each term is 1 or more. |

- **Result:** A double-precision number.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `terms` is empty, or a term after the first is below 1.
  - The value is not finite.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(cf_value);
say cf_value( [ 3, 7, 15, 1 ] );
```

```text
3.14159292035398
```

- **Method:** It works from the last term back to the first, with one division for each term.

### `best_rational`

- **In plain words:** Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. Use it when you want a simple fraction, such as 22/7 for pi, and you know the largest bottom number that you accept.
- **Call:** `my ($p, $q) = best_rational($x, $max_den);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(best_rational);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | The number to approximate. | Finite. 0, or from 2^-30 up to (not including) 2^30 in size. |
  | `maxDen (Perl: max_den)` | integer | none | The largest denominator that you accept. | From 1 up to 2^31. |

- **Result:** A list `(p, q)`: the numerator and the denominator.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `x` is not finite.
  - `maxDen` is outside 1 to 2^31.
  - `x` is not 0 and its size is outside 2^-30 up to (not including) 2^30.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(best_rational);
my ( $p, $q ) = best_rational( 3.141592653589793, 1000 );
say "$p/$q";
```

```text
355/113
```

- **Method:** It uses the convergents and the half-way fractions of the continued fraction of `x`, and it picks the closest one.

### `rational_within`

- **In plain words:** Finds the fraction with the smallest bottom number that is still close enough to a number. Use it when you know how much error you accept, and you want the simplest fraction.
- **Call:** `my ($p, $q) = rational_within($x, $tol);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(rational_within);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | The number to approximate. | Finite. 0, or from 2^-30 up to (not including) 2^30 in size. |
  | `tol` | number | none | The largest error that you accept. | Finite, from 2^-30 to 2^30. |

- **Result:** A list `(p, q)`: the numerator and the denominator.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `x` or `tol` is not finite.
  - `tol` is outside 2^-30 to 2^30.
  - `x` is not 0 and its size is outside 2^-30 up to (not including) 2^30.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(rational_within);
my ( $p, $q ) = rational_within( 0.3333, 0.001 );
say "$p/$q";
```

```text
1/3
```

- **Method:** It looks for the simplest fraction in the range from `x - tol` to `x + tol` with the continued-fraction steps.

### `farey_neighbors`

- **In plain words:** Finds the two fractions that stand next to a fraction in the Farey list. The Farey list holds all reduced fractions with a denominator up to a limit `n`. Use it to find the closest fractions on each side of a fraction.
- **Call:** `my ($lp, $lq, $rp, $rq) = farey_neighbors($p, $q, $n);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(farey_neighbors);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | integer | none | The numerator of the fraction. | Reduced with `q`. Size up to 2^31. |
  | `q` | integer | none | The denominator of the fraction. | Not 0. |
  | `n` | integer | none | The largest denominator allowed in the list. | From `q` up to 2^31. |

- **Result:** A list `(lp, lq, rp, rq)`: the left neighbor lp/lq and the right neighbor rp/rq.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `q` is 0.
  - `p` and `q` have a common factor, or the size of `p` is above 2^31.
  - `n` is outside `q` to 2^31.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(farey_neighbors);
my ( $lp, $lq, $rp, $rq ) = farey_neighbors( 1, 2, 5 );
say "$lp/$lq $rp/$rq";
```

```text
2/5 3/5
```

- **Method:** It uses the continued fraction of p/q to find the neighbors.

### `simplest_between`

- **In plain words:** Finds the fraction with the smallest denominator that lies strictly between two fractions. Use it to find the simplest fraction in a range.
- **Call:** `my ($p, $q) = simplest_between($p1, $q1, $p2, $q2);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(simplest_between);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p1` | integer | none | The numerator of the lower end. | Size up to 2^31. |
  | `q1` | integer | none | The denominator of the lower end. | Not 0. |
  | `p2` | integer | none | The numerator of the upper end. | Size up to 2^31. |
  | `q2` | integer | none | The denominator of the upper end. | Not 0. The lower end must be below the upper end. |

- **Result:** A list `(p, q)`.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `q1` or `q2` is 0.
  - `p1` or `p2` has a size above 2^31.
  - The ends are not in order.
  - The result does not fit in its type.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(simplest_between);
my ( $p, $q ) = simplest_between( 1, 3, 1, 2 );
say "$p/$q";
```

```text
2/5
```

- **Method:** It walks down the continued fractions of both ends until they differ.

### `sqrt_cf`

- **In plain words:** Gives the continued fraction of the square root of a whole number. The terms repeat after a while. Use it to see the pattern of a square root, or as the first step to solve a Pell equation.
- **Call:** `my ($root, $period) = sqrt_cf($n, \@terms);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(sqrt_cf);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none | The whole number. | 0 to 2^64 minus 1. |
  | `terms` | array ref | none | Output list for the repeating terms. | May be empty or short. |

- **Result:** A list `(root, period)`: the first term and the length of the repeating part.
- **Errors:** This function never fails. A short `terms` list only means that some terms are not written.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(sqrt_cf);
my @terms = (0) x 4;
my ( $root, $period ) = sqrt_cf( 23, \@terms );
say "root=$root period=$period terms=@terms";
```

```text
root=4 period=4 terms=1 3 1 8
```

- **Method:** It uses the exact integer steps of the continued fraction of a square root.

### `pell`

- **In plain words:** Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. Use it when you need whole-number solutions of this equation.
- **Call:** `my ($x, $y) = pell($n);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(pell);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none | The whole number in the equation. | 0 to 2^64 minus 1. Not a perfect square. |

- **Result:** A list `(x, y)`: the smallest solution with y above 0.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `n` is a perfect square (this includes 0 and 1).
  - x or y does not fit in a 64-bit whole number.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(pell);
my ( $x, $y ) = pell(61);
say "x=$x y=$y";
```

```text
x=1766319049 y=226153980
```

- **Method:** It runs the continued fraction of the square root of `n` and checks the convergents until one solves the equation.

### `quadratic_cf`

- **In plain words:** Gives the continued fraction of (p + the square root of d) divided by q. The terms have a start part and then repeat. Use it to see the pattern of a number that has a square root in it.
- **Call:** `my ($pre, $per) = quadratic_cf($p, $q, $d, \@terms);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(quadratic_cf);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | integer | none | The whole number added to the root. | Size up to 2^20. |
  | `q` | integer | none | The divisor. | Not 0. Size up to 2^20. It must divide d minus p times p. |
  | `d` | integer | none | The number under the root. | Not a perfect square. Up to 2^40. |
  | `terms` | array ref | none | Output list for the terms. | May be short. The function writes the part that fits. |

- **Result:** A list `(preperiod, period)`. The terms go into `terms`.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `d` is a perfect square or is above 2^40.
  - `q` is 0 or its size is above 2^20.
  - The size of `p` is above 2^20.
  - `q` does not divide d minus p times p.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(quadratic_cf);
my @terms = (0) x 6;
my ( $pre, $per ) = quadratic_cf( 0, 1, 7, \@terms );
say "pre=$pre per=$per terms=@terms";
```

```text
pre=1 per=4 terms=2 1 1 1 4 0
```

- **Method:** It uses the exact integer steps of the continued fraction of a quadratic irrational, and it stops when a state comes back.

### `pell_negative`

- **In plain words:** Solves the negative Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to -1. Not every n has a solution. Use it when you need that equation.
- **Call:** `my ($x, $y) = pell_negative($n);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(pell_negative);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none | The whole number in the equation. | Not a perfect square. |

- **Result:** A list `(x, y)`: the smallest solution.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `n` is a perfect square.
  - The equation has no solution for `n` (the repeating part is even).
  - x or y does not fit in a 64-bit whole number.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(pell_negative);
my ( $x, $y ) = pell_negative(13);
say "x=$x y=$y";
```

```text
x=18 y=5
```

- **Method:** It runs the continued fraction of the square root of `n` and uses the length of its repeating part.

### `pell_nth`

- **In plain words:** Gives the k-th solution of the Pell equation, counted from the smallest. Use it when you need more than the smallest solution.
- **Call:** `my ($x, $y) = pell_nth($n, $k);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(pell_nth);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none | The whole number in the equation. | Not a perfect square. |
  | `k` | integer | none | Which solution you want. | 1 or more. |

- **Result:** A list `(x, y)` as decimal strings.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `n` is a perfect square.
  - `k` is 0.
  - x or y does not fit in a 64-bit whole number.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(pell_nth);
my ( $x, $y ) = pell_nth( 2, 3 );
say "x=$x y=$y";
```

```text
x=99 y=70
```

- **Method:** It raises the smallest solution to the power k with whole-number steps.

### `pell_general`

- **In plain words:** Lists the basic whole-number solutions of x times x minus n times y times y equal to c, for a small c. Use it when the right side is not 1.
- **Call:** `my $count = pell_general($n, $c, \@out);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(pell_general);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none | The whole number in the equation. | Not a perfect square. At least 2. |
  | `c` | integer | none | The right side. | Not 0. The square of c is below n. |
  | `out` | array ref | none | Output list of `[x, y]` pairs. | May be short. The function writes the part that fits. |

- **Result:** The full count of solutions. `out` holds `[x, y]` pairs.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `n` is a perfect square or below 2.
  - `c` is 0, or the square of `c` is not below `n`.
  - A number does not fit in a 64-bit whole number.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(pell_general);
my @out = ( [ 0, 0 ] ) x 4;
my $count = pell_general( 13, 3, \@out );
say "count=$count first=@{ $out[0] }";
```

```text
count=2 first=4 1
```

- **Method:** It checks the small values of y up to the smallest Pell solution and keeps those that give a whole x.

### `pell_general_next`

- **In plain words:** Gives the next solution of a Pell equation from a known solution. Use it to walk along the solutions of x times x minus n times y times y equal to c.
- **Call:** `my ($x, $y) = pell_general_next($n, $x0, $y0);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(pell_general_next);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none | The whole number in the equation. | Not a perfect square. At least 2. |
  | `x` | integer | none | The x of the known solution. | The function does not check it. |
  | `y` | integer | none | The y of the known solution. | Above 0. |

- **Result:** A list `(x, y)` as decimal strings.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `n` is a perfect square or below 2.
  - `y` is 0.
  - The result does not fit in a 64-bit whole number.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(pell_general_next);
my ( $x, $y ) = pell_general_next( 2, 3, 2 );
say "x=$x y=$y";
```

```text
x=17 y=12
```

- **Method:** It multiplies the known solution by the smallest solution of the Pell equation.

### `pade`

- **In plain words:** Turns the first terms of a power series into a fraction of two short polynomials. Use it when a long sum of powers is slow or poor, and you want a short formula that matches it.
- **Call:** `pade(\@c, \@num, \@den, \@work);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(pade);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | array ref | none | The series factors, from the lowest power up. | At least L + M + 1 entries, all finite. L is the length of `num` minus 1. M is the length of `den` minus 1. |
  | `num` | array ref | none | Output list for the top polynomial. | Not empty. |
  | `den` | array ref | none | Output list for the bottom polynomial. | Not empty. |
  | `work` | array ref | none | A scratch list. | At least M times (M + 1) entries. |

- **Result:** Nothing. `num` and `den` hold the factors from the lowest power up. The first entry of `den` is 1.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `num` or `den` is empty.
  - `c` is too short or has a value that is not finite.
  - `work` is too short.
  - The equations have no single answer, or an answer is not finite.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(pade);
my @c    = ( 1, 1, 0.5, 1 / 6, 1 / 24 );
my @num  = (0) x 3;
my @den  = (0) x 3;
my @work = (0) x 6;
pade( \@c, \@num, \@den, \@work );
say join q{ }, map { sprintf '%.4f', $_ } @num, @den;
```

```text
1.0000 0.5000 0.0833 1.0000 -0.5000 0.0833
```

- **Method:** It solves a small set of linear equations by Gaussian elimination.

### `pade_eval`

- **In plain words:** Gives the value of a fraction of two polynomials at one point. Use it to check or use the result of `pade`.
- **Call:** `my $value = pade_eval(\@num, \@den, $x);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(pade_eval);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `num` | array ref | none | The top polynomial factors, from the lowest power up. | Finite. Not empty. |
  | `den` | array ref | none | The bottom polynomial factors, from the lowest power up. | Finite. Not empty. |
  | `x` | number | none | The point. | Finite. |

- **Result:** A double-precision number: the top divided by the bottom at `x`.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `num`, `den` or `x` is empty or not finite.
  - The bottom is zero at `x`.
  - The result is not finite.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(pade_eval);
say pade_eval( [ 1, 1 ], [ 1, -1 ], 0.5 );
```

```text
3
```

- **Method:** It computes both polynomials with Horner's rule and divides.

### `series_reciprocal`

- **In plain words:** Gives the power series of one divided by a power series. Use it to invert a series.
- **Call:** `series_reciprocal(\@f, \@out);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(series_reciprocal);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | array ref | none | The factors of the series, from the lowest power up. | Finite. The first factor is not 0. |
  | `out` | array ref | none | Output list for the factors of 1/f. | 1 to 32 entries. The function reads that many factors of `f`. |

- **Result:** Nothing. `out` holds the factors from the lowest power up.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `out` has fewer than 1 or more than 32 entries.
  - `f` has too few entries, or a value that is not finite.
  - The first factor of `f` is not allowed. The first factor is not 0.
  - An output value is not finite.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(series_reciprocal);
my @out = (0) x 5;
series_reciprocal( [ 1, -1, 0, 0, 0 ], \@out );
say join q{ }, map { sprintf '%.4f', $_ } @out;
```

```text
1.0000 1.0000 1.0000 1.0000 1.0000
```

- **Method:** It uses the recurrence for the factors of 1/f, one factor after the other.

### `series_exp`

- **In plain words:** Gives the power series of the exponential of a power series. Use it to get exp(f) as a sum of powers.
- **Call:** `series_exp(\@f, \@out);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(series_exp);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | array ref | none | The factors of the series, from the lowest power up. | Finite. Finite. |
  | `out` | array ref | none | Output list for the factors of exp(f). | 1 to 32 entries. The function reads that many factors of `f`. |

- **Result:** Nothing. `out` holds the factors from the lowest power up.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `out` has fewer than 1 or more than 32 entries.
  - `f` has too few entries, or a value that is not finite.
  - The first factor of `f` is not allowed. Finite.
  - An output value is not finite.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(series_exp);
my @out = (0) x 5;
series_exp( [ 0, 1, 0, 0, 0 ], \@out );
say join q{ }, map { sprintf '%.4f', $_ } @out;
```

```text
1.0000 1.0000 0.5000 0.1667 0.0417
```

- **Method:** It uses the recurrence for the factors of exp(f), one factor after the other.

### `series_log`

- **In plain words:** Gives the power series of the natural logarithm of a power series. Use it to get log(f) as a sum of powers.
- **Call:** `series_log(\@f, \@out);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(series_log);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `f` | array ref | none | The factors of the series, from the lowest power up. | Finite. The first factor is above 0. |
  | `out` | array ref | none | Output list for the factors of log(f). | 1 to 32 entries. The function reads that many factors of `f`. |

- **Result:** Nothing. `out` holds the factors from the lowest power up.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `out` has fewer than 1 or more than 32 entries.
  - `f` has too few entries, or a value that is not finite.
  - The first factor of `f` is not allowed. The first factor is above 0.
  - An output value is not finite.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(series_log);
my @out = (0) x 5;
series_log( [ 1, 1, 0, 0, 0 ], \@out );
say join q{ }, map { sprintf '%.4f', $_ } @out;
```

```text
0.0000 1.0000 -0.5000 0.3333 -0.2500
```

- **Method:** It uses the recurrence for the factors of log(f), one factor after the other.

### `pslq`

- **In plain words:** Looks for whole numbers that combine a list of numbers into zero. Use it when you think that numbers such as ln 2, ln 3 and ln 6 are tied by a simple rule. A result is a strong hint, not a proof.
- **Call:** `my $steps = pslq(\@x, $max_coeff, $max_iter, \@rel);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(pslq);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | array ref | none | The numbers. | 2 to 8 entries, all finite. |
  | `maxCoeff (Perl: max_coeff)` | integer | none | The largest factor that you accept. | 1 or more. |
  | `maxIter (Perl: max_iter)` | integer | steps | The most steps that the search may take. | Any whole number. |
  | `rel` | array ref | none | Output list for the answer. | One entry for each number in `x`. |

- **Result:** The count of steps. `rel` holds the whole-number factors.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `x` has fewer than 2 or more than 8 entries, or a value is not finite.
  - `rel` has the wrong length.
  - `max_coeff` is below 1.
  - No relation is found within `max_coeff`, the norm bound or `max_iter` steps.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(pslq);
my @x   = ( log(2), log(3), log(6) );
my @rel = (0) x 3;
my $steps = pslq( \@x, 100, 1000, \@rel );
say "steps=$steps rel=@rel";
```

```text
steps=1 rel=1 1 -1
```

- **Method:** It runs the PSLQ search, which reduces the numbers step by step until a relation shows.

### `lll_reduce`

- **In plain words:** Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. Use it when you have a list of whole-number vectors and you want a simpler list that gives the same points.
- **Call:** `my $swaps = lll_reduce(\@basis, $dim);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(lll_reduce);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `basis` | array ref | none | The vectors, one after the other. | Each entry has a size up to 2^20. 1 to 8 vectors that do not depend on each other. |
  | `dim` | integer | none | The length of each vector. | From 1 to 8. |

- **Result:** The count of swaps. `basis` holds the reduced vectors.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `dim` is outside 1 to 8.
  - The length of `basis` is not `dim` times 1 to 8.
  - An entry has a size above 2^20.
  - The vectors depend on each other (this includes a zero vector), or a number overflows.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(lll_reduce);
my @basis = ( 201, 37, 1648, 297 );
my $swaps = lll_reduce( \@basis, 2 );
say "swaps=$swaps basis=@basis";
```

```text
swaps=2 basis=1 32 40 1
```

- **Method:** It runs the LLL method with exact whole numbers.

### `hermite_normal_form`

- **In plain words:** Turns a whole-number matrix into its row Hermite form, a standard stair-step form. Use it to find the rank of a matrix of whole numbers and a simple form of its rows.
- **Call:** `my $rank = hermite_normal_form(\@a, $cols);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(hermite_normal_form);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | array ref | none | The matrix, row by row. The function changes it. | Rows plus columns is at most 8. |
  | `cols` | integer | none | The count of columns. | 1 or more. It divides the length of `a`. |

- **Result:** The rank. `a` holds the Hermite form.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `cols` or the shape of `a` is not allowed.
  - A number overflows.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(hermite_normal_form);
my @a = ( 2, 4, 6, 4, 8, 12, 1, 1, 1 );
my $rank = hermite_normal_form( \@a, 3 );
say "rank=$rank a=@a";
```

```text
rank=2 a=1 1 1 0 2 4 0 0 0
```

- **Method:** It uses whole-number row operations.

### `smith_normal_form`

- **In plain words:** Finds the Smith form of a whole-number matrix: a list of factors where each one divides the next. Use it to learn the structure of a matrix of whole numbers.
- **Call:** `my $rank = smith_normal_form(\@a, $cols, \@diag);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(smith_normal_form);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | array ref | none | The matrix, row by row. The function uses it as work space. | Rows plus columns is at most 8. |
  | `cols` | integer | none | The count of columns. | 1 or more. |
  | `diag` | array ref | none | Output list for the factors. | At least the smaller of the row count and the column count. |

- **Result:** The rank. `diag` holds the factors.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `cols`, the shape of `a` or the length of `diag` is not allowed.
  - A number overflows.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(smith_normal_form);
my @a    = ( 2, 4, 4, -6, 6, 12, 10, -4, 16 );
my @diag = (0) x 3;
my $rank = smith_normal_form( \@a, 3, \@diag );
say "rank=$rank diag=@diag";
```

```text
rank=3 diag=2 2 252
```

- **Method:** It uses whole-number row and column operations.

### `integer_kernel`

- **In plain words:** Finds whole-number vectors that a matrix sends to zero. Use it to find the whole-number solutions of A x = 0.
- **Call:** `my $n = integer_kernel(\@a, $cols, \@kernel);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(integer_kernel);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | array ref | none | The matrix, row by row. | Rows plus columns is at most 8. |
  | `cols` | integer | none | The count of columns. | 1 or more. |
  | `kernel` | array ref | none | Output list for the vectors, one after the other. | At least `cols` times `cols` entries. |

- **Result:** The count of vectors. `kernel` holds them, and the rest is zero.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `cols`, the shape of `a` or the length of `kernel` is not allowed.
  - A number overflows.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(integer_kernel);
my @a      = ( 1, 2, 3, 4, 5, 6 );
my @kernel = (0) x 9;
my $n = integer_kernel( \@a, 3, \@kernel );
say "n=$n kernel=@kernel";
```

```text
n=1 kernel=1 -2 1 0 0 0 0 0 0
```

- **Method:** It uses whole-number row operations.

### `solve_integer`

- **In plain words:** Finds a whole-number solution of A x = b. Use it when only whole numbers are allowed in the answer.
- **Call:** `solve_integer(\@a, $cols, \@b, \@x);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(solve_integer);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | array ref | none | The matrix, row by row. | Rows plus columns is at most 8. |
  | `cols` | integer | none | The count of columns. | 1 or more. |
  | `b` | array ref | none | The right side. | One entry for each row. |
  | `x` | array ref | none | Output list for the solution. | At least `cols` entries. |

- **Result:** Nothing. `x` holds the solution. Free values are 0.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `cols`, `a`, `b` or `x` has a shape that is not allowed.
  - A number overflows.
  - The equations have no whole-number solution.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(solve_integer);
my @x = (0) x 2;
solve_integer( [ 2, 0, 0, 3 ], 2, [ 4, 9 ], \@x );
say "x=@x";
```

```text
x=2 3
```

- **Method:** It uses whole-number row operations.

### `find_poly`

- **In plain words:** Looks for a polynomial with whole-number factors that has your number as a root. Use it when you suspect that a number is an algebraic number, such as the square root of 2. A result is a candidate, not a proof.
- **Call:** `find_poly($x, $max_coeff, $max_iter, \@coeffs);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(find_poly);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | The number. | Finite. |
  | `maxCoeff (Perl: max_coeff)` | integer | none | The largest factor that you accept. | 1 or more. |
  | `maxIter (Perl: max_iter)` | integer | steps | The most steps that the search may take. | Any whole number. |
  | `coeffs` | array ref | none | Output list for the factors, from the lowest power up. | 2 to 8 entries. The length sets the highest power plus 1. |

- **Result:** Nothing. `coeffs` holds the factors.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `x` is not finite.
  - `coeffs` has fewer than 2 or more than 8 entries.
  - `max_coeff` is below 1.
  - No relation is found within the limits.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(find_poly);
my @coeffs = (0) x 3;
find_poly( sqrt(2), 100, 1000, \@coeffs );
say "coeffs=@coeffs";
```

```text
coeffs=-2 0 1
```

- **Method:** It runs PSLQ on the powers of `x`.

### `identify_linear`

- **In plain words:** Looks for a simple rule that ties your number to known numbers, such as pi. Use it when you think that your number is a fraction-sized mix of constants. A result is a candidate, not a proof.
- **Call:** `identify_linear($x, \@basis, $max_coeff, $max_iter, \@coeffs);` (module `Math::RiceMath::Expmath`, import with `use Math::RiceMath::Expmath qw(identify_linear);`)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | The number. | Finite. |
  | `basis` | array ref | none | The known numbers. Add 1 to the list if the relation may have a constant part. | 1 to 7 entries, all finite. |
  | `maxCoeff (Perl: max_coeff)` | integer | none | The largest factor that you accept. | 1 or more. |
  | `maxIter (Perl: max_iter)` | integer | steps | The most steps that the search may take. | Any whole number. |
  | `coeffs` | array ref | none | Output list for the factors. | One entry for `x` and one for each known number: 2 to 8 entries. |

- **Result:** Nothing. `coeffs` holds the factor of `x` first, then the factor of each known number.
- **Errors:** Each error is an exception object (see [Errors](#errors)). The function gives an error when:
  - `x` or a known number is not finite.
  - `basis` has fewer than 1 or more than 7 entries.
  - `coeffs` has the wrong length.
  - `max_coeff` is below 1.
  - No relation is found within the limits, or the relation does not use `x`.
  Correct the input that the error names.
- **Example:**

```perl
use feature 'say';
use Math::RiceMath::Expmath qw(identify_linear);
my $pi     = 4 * atan2( 1, 1 );
my @coeffs = (0) x 3;
identify_linear( 0.5 + 2 * $pi, [ 1, $pi ], 100, 1000, \@coeffs );
say "coeffs=@coeffs";
```

```text
coeffs=2 -1 -4
```

- **Method:** It runs PSLQ on `x` and the known numbers.

## Errors

A function throws an object when it fails. Catch it with `eval`:

```perl
my $ok  = eval { pell(49); 1 };
my $err = $@;
```

- The class is `Math::RiceMath::Expmath::Error::InvalidInput` (an argument is wrong) or `Math::RiceMath::Expmath::Error::NoValue` (the inputs are valid, but no result exists). Both are subclasses of `Math::RiceMath::Expmath::Error`. Test with `->isa`.
- The fields are read with the methods `kind` (`InvalidInput` or `NoValue`), `message`, `reason` and `name` (the argument; it is empty for `NoValue`).
- The object turns into the message when you print it.
- An output list keeps any part that was written before the error.

## Number types

- Numbers are Perl numbers, which are double-precision floats (`float64`). The module has no single-precision mode. All values are plain numbers with no unit.
- Whole numbers that can be larger than a double keeps (`pell_nth`, `pell_general_next`) come back as decimal strings.
- Lists are array references. Coefficients go from the lowest power up. Matrices go row by row in one flat list.

## Accuracy

The tests compare each function with exact whole-number answers and with high-precision reference values.
For every function that gives whole numbers, the largest difference is 0: the answers are exact.
For float results, each test row has its own error bound, and the largest error in all rows stays inside it.
Float work uses double arithmetic in the same order as the Rust code, so a result can differ from the Rust result in the last bits.
The [validation report](https://github.com/ricemath/ricemath-expmath/blob/main/docs/validation-report.json) lists the rows and the largest error of each function that has reference rows. The test `tests/validation_report_coverage.rs` names the functions that are not in the report.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-expmath/blob/main/CHANGELOG.md).

- **Next release:** plain-language pages for the library and for each function.
- **0.1.1 (2026-12-08):** the version of the Rust crate. The Perl module gives the same functions as the Go package. It is on CPAN: `cpanm Math::RiceMath::Expmath` installs version 0.1.2. To build it from a checkout of this repository, see the install section above.
- **0.1.0 (2026-12-08):** first release of the Rust crate.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-expmath/issues).

The batch functions are in the Rust library only.
Not in this language: batch_kernel, pade_eval_batch, series_reciprocal_batch

## Technical notes

This part is for people who work on the module.

- It is a pure-Perl port of the Rust functions. Integer work uses `Math::BigInt`. Float work uses double arithmetic in the operation order of the Rust code.
- The checked example script is `perl/examples/example.pl`. The test `perl/t/20-docs.t` runs it and compares the output with the block below. The same test runs every example of this page.
- The gate runs `perl -c` and `podchecker` on every Perl file, `perlcritic` at severity 3 with `perl/.perlcriticrc`, `perltidy` with `perl/.perltidyrc` (no change allowed), and `prove -I perl/lib -r perl/t`. A suppression has the form `## no critic (Policy::Name) -- reason`.

Complete example program:

```perl
package main;

use feature 'say';

use 5.020;
use strict;
use warnings;

use Math::RiceMath::Expmath qw(best_rational pell sqrt_cf cf_value pade_eval);

my ( $p, $q ) = best_rational( 0.75, 100 );
say "best_rational(0.75, 100) = $p/$q";

my @terms = (0) x 4;
my ( $root, $period ) = sqrt_cf( 23, \@terms );
say "sqrt_cf(23) root=$root period=$period terms=@terms";

my ( $x, $y ) = pell(61);
say "pell(61) x=$x y=$y";

say 'cf_value([1, 2, 2, 2]) = ' . cf_value( [ 1, 2, 2, 2 ] );
say 'pade_eval([1, 1], [1, -1], 0.5) = ' . pade_eval( [ 1, 1 ], [ 1, -1 ], 0.5 );

my $ok  = eval { pell(49); 1 };
my $err = $@;
if ( !$ok && ref $err && $err->isa('Math::RiceMath::Expmath::Error') ) {
    say 'error: ' . $err->kind . ' ' . $err->name;
}

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
best_rational(0.75, 100) = 3/4
sqrt_cf(23) root=4 period=4 terms=1 3 1 8
pell(61) x=1766319049 y=226153980
cf_value([1, 2, 2, 2]) = 1.41666666666667
pade_eval([1, 1], [1, -1], 0.5) = 3
error: InvalidInput n
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
