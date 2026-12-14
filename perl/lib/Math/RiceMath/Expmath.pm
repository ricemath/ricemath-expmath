package Math::RiceMath::Expmath;

use 5.020;
use strict;
use warnings;

use Exporter qw(import);

our $VERSION = 'v0.1.1';
use Math::RiceMath::Expmath::Error;
use Math::RiceMath::Expmath::Contfrac qw(cf_terms convergents cf_value);
use Math::RiceMath::Expmath::Lll @Math::RiceMath::Expmath::Lll::EXPORT_OK;
use Math::RiceMath::Expmath::Pade @Math::RiceMath::Expmath::Pade::EXPORT_OK;
use Math::RiceMath::Expmath::Pslq     qw(pslq);
use Math::RiceMath::Expmath::Identify qw(find_poly identify_linear);
use Math::RiceMath::Expmath::Quadratic @Math::RiceMath::Expmath::Quadratic::EXPORT_OK;
use Math::RiceMath::Expmath::Rational @Math::RiceMath::Expmath::Rational::EXPORT_OK;
our @EXPORT_OK = (
    qw(pslq find_poly identify_linear),             qw(cf_terms convergents cf_value),
    @Math::RiceMath::Expmath::Lll::EXPORT_OK,       @Math::RiceMath::Expmath::Pade::EXPORT_OK,
    @Math::RiceMath::Expmath::Quadratic::EXPORT_OK, @Math::RiceMath::Expmath::Rational::EXPORT_OK
);

1;

__END__

=head1 NAME

Math::RiceMath::Expmath - Pure-Perl experimental mathematics

=head1 SYNOPSIS

    use Math::RiceMath::Expmath ();

=head1 DESCRIPTION

A pure-Perl port of RiceMath Expmath, requiring Perl 5.20 or newer and
no runtime dependencies outside the Perl core. Functions are exported on request.

=head2 cf_terms(x, terms)

Writes into the supplied nonempty array reference and returns C<(n, complete)>.
Expands the exact binary value of finite x, zero or C<2^-62 E<lt>= |x| E<lt> 2^62>.
Truncation leaves complete false. Throws InvalidInput or NoValue.

=head2 convergents(terms, p, q)

Writes exact i64 numerators and denominators into equal-length array references.
Terms must be nonempty; all after the first must be positive integers.
Returns nothing. Throws InvalidInput for invalid terms or output lengths,
or NoValue on i64 multiplication or addition overflow.

=head2 cf_value(terms)

Returns the double-precision value by backwards evaluation. Terms obey the same
rules as convergents. Throws InvalidInput for invalid terms or NoValue if nonfinite.

=head2 lll_reduce(basis, dim)

Reduces basis in place; returns swaps. Requires 1..8 vectors and dimensions, entries bounded by 2^20.
Throws InvalidInput for shape/range, NoValue for dependence or i64 overflow.

=head2 hermite_normal_form(a, cols)

Writes row Hermite form; returns rank. Requires 1..8 rows/columns, entries bounded by 2^20.
Throws InvalidInput for shape/range or NoValue for overflow.

=head2 smith_normal_form(a, cols, diag)

Uses a as workspace; returns rank, writes min(rows, cols) invariant factors, preserves diag tail.
Hermite bounds apply. Throws InvalidInput for shape/range/short diag or NoValue for overflow.

=head2 integer_kernel(a, cols, kernel)

Returns dimension; writes canonical row basis and zeros to kernel (at least cols squared entries).
Requires positive rows/cols, rows + cols <= 8, entries bounded by 2^20. Throws InvalidInput or NoValue.

=head2 solve_integer(a, cols, b, x)

Writes canonical integer solution and zeros x tail. Kernel bounds apply; b has rows entries bounded
by 2^20; x holds at least cols entries. Throws InvalidInput or NoValue for overflow/no solution.

=head2 pade(c, num, den, work)

Writes the Pade numerator and denominator, normalized to den[0] = 1.
For L = length(num)-1 and M = length(den)-1, c needs L+M+1 finite entries
and work needs M*(M+1) entries. Extra c and work entries are ignored.
Returns nothing. Throws InvalidInput before writes for empty outputs, short or
nonfinite c, or short work; NoValue for singular systems or nonfinite output.

=head2 pade_eval(num, den, x)

Returns num(x)/den(x), using Horner evaluation. Requires nonempty finite
coefficient arrays and finite x. Throws InvalidInput for invalid arguments,
or NoValue for a zero/undefined denominator or nonfinite quotient.

=head2 series_reciprocal(f, out)

Writes 1/f through length(out)-1. Requires 1..32 output entries, enough finite
used f coefficients and nonzero f[0]. Extra f entries are ignored.
Returns nothing. Throws InvalidInput for these checks or NoValue for nonfinite
output; the successfully written prefix is retained.

=head2 series_exp(f, out)

Writes exp(f). Uses the same length and finiteness checks and errors as
series_reciprocal, with no restriction on f[0]. Returns nothing.

=head2 series_log(f, out)

Writes log(f). Uses the same checks and errors as series_reciprocal but requires
f[0] strictly positive. Returns nothing. All series use increasing powers.

=head2 pslq(x, max_coeff, max_iter, rel)

Writes a primitive integer relation for 2..8 finite doubles; returns iterations.
The first nonzero coefficient is positive, with magnitude at most max_coeff.
Zero input returns its unit vector even with no iterations. Tolerance is C<2^-39>.
Throws InvalidInput or NoValue.

=head2 find_poly(x, max_coeff, max_iter, coeffs)

Writes 2..8 coefficients in increasing powers of finite x. Returns nothing.
The last nonzero coefficient is positive. Throws InvalidInput or NoValue.

=head2 identify_linear(x, basis, max_coeff, max_iter, coeffs)

Writes C<c0*x + sum(ci*basis[i-1]) = 0>, with c0 positive.
Requires 1..7 finite basis entries and one more output entry. Returns nothing.
Throws InvalidInput or NoValue, including relations confined to the basis.
Identification results are numerical candidates, not proofs.

=head2 farey_neighbors(p, q, n)

Returns C<(lp, lq, rp, rq)>, the neighbors of reduced p/q among fractions with
denominator at most n. Throws InvalidInput.

=head2 simplest_between(p1, q1, p2, q2)

Returns C<(p, q)>, the fraction with the smallest denominator strictly between
two ordered fractions. Throws InvalidInput.

=head2 best_rational(x, max_den)

Returns C<(p, q)>, the fraction nearest to finite x with denominator at most max_den.
Throws InvalidInput or NoValue.

=head2 rational_within(x, tol)

Returns C<(p, q)>, the fraction with the smallest denominator within tol of x.
Throws InvalidInput or NoValue.

=head2 Errors

Errors are Math::RiceMath::Expmath::Error objects with InvalidInput and NoValue
subclasses, Rust-compatible stringification, and kind, message, reason and name
accessors. Output buffers retain any prefix written before an error.

=head1 LICENSE

Copyright Kevin J. Rice.

Licensed under MIT OR Apache-2.0, at your option.

=cut
