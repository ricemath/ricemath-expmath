# Perl binding

## Status

The Perl port `Math::RiceMath::Expmath` is in `perl/`. It is not on CPAN and is not published.

## Why this route

It is a pure-Perl port of the Rust functions. It needs no compiler and no native library, only Perl 5.20 or newer and the Perl core.
Integer work uses `Math::BigInt`; float work uses double arithmetic in the operation order of the Rust code.

## Setup

Run Perl with the library directory on the include path:

```text
perl -Iperl/lib perl/examples/example.pl
```

Or build the dist with `cd perl && perl Makefile.PL && make test`. Functions are exported on request:

```text
use Math::RiceMath::Expmath qw(best_rational pell);
```

## API

Output arrays are array references with slots allocated by the caller; functions write into those slots.
For example, `my @terms = (0) x 4` provides four slots for `sqrt_cf`.
A function that returns a list returns it in list context.

| Function | Arguments | Result |
| --- | --- | --- |
| `cf_terms` | x, terms | `(n, complete)` |
| `convergents` | terms, p, q | nothing; fills p and q |
| `cf_value` | terms | double |
| `lll_reduce` | basis, dim | swaps |
| `hermite_normal_form` | a, cols | rank |
| `smith_normal_form` | a, cols, diag | rank |
| `integer_kernel` | a, cols, kernel | dimension |
| `solve_integer` | a, cols, b, x | nothing; fills x |
| `pade` | c, num, den, work | nothing; fills num and den |
| `pade_eval` | num, den, x | double |
| `series_reciprocal` | f, out | nothing; fills out |
| `series_exp` | f, out | nothing; fills out |
| `series_log` | f, out | nothing; fills out |
| `pslq` | x, max_coeff, max_iter, rel | iterations |
| `find_poly` | x, max_coeff, max_iter, coeffs | nothing; fills coeffs |
| `identify_linear` | x, basis, max_coeff, max_iter, coeffs | nothing; fills coeffs |
| `sqrt_cf` | n, terms | `(root, period)` |
| `pell` | n | `(x, y)` |
| `pell_negative` | n | `(x, y)` |
| `quadratic_cf` | p, q, d, terms | `(preperiod, period)`; fills terms |
| `pell_nth` | n, k | `(x, y)` as decimal strings |
| `pell_general` | n, c, out | solution count; fills out with `[x, y]` pairs |
| `pell_general_next` | n, x, y | next `(x, y)` as decimal strings |
| `farey_neighbors` | p, q, n | `(lp, lq, rp, rq)` |
| `simplest_between` | p1, q1, p2, q2 | `(p, q)` |
| `best_rational` | x, max_den | `(p, q)` |
| `rational_within` | x, tol | `(p, q)` |

## Errors

A function throws an object of `Math::RiceMath::Expmath::Error::InvalidInput` or `Math::RiceMath::Expmath::Error::NoValue`.
Both are subclasses of `Math::RiceMath::Expmath::Error`. Test with `->isa`. The object has the methods `kind`, `message`, `reason` and `name`,
and it stringifies to the message. An output array keeps any prefix written before the error.

## Lint and tests

The gate runs `perl -c` and `podchecker` on every Perl file, `perlcritic` at severity 3 with `perl/.perlcriticrc`,
`perltidy` with `perl/.perltidyrc` (no change allowed), and `prove -I perl/lib -r perl/t`.
A suppression has this form and needs a reason:

```text
## no critic (Policy::Name) -- reason
```

## Example

```perl
package main;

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
