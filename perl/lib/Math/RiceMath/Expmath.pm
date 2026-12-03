package Math::RiceMath::Expmath;

use 5.020;
use strict;
use warnings;

use Exporter qw(import);

our $VERSION = '0.1.0';
use Math::RiceMath::Expmath::Error;
use Math::RiceMath::Expmath::Contfrac qw(cf_terms convergents cf_value);
use Math::RiceMath::Expmath::Lll
    qw(lll_reduce hermite_normal_form smith_normal_form integer_kernel solve_integer);
our @EXPORT_OK
    = qw(cf_terms convergents cf_value lll_reduce hermite_normal_form smith_normal_form integer_kernel solve_integer);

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

Reduces the row-major basis array reference in place and returns the swap count.
Dimensions and vector counts are 1 through 8; entries have magnitude at most 2^20.
Throws InvalidInput for shape or range, NoValue for dependence or i64 overflow.

=head2 hermite_normal_form(a, cols)

Writes canonical row Hermite form into a and returns rank. The matrix has 1 through
8 rows and columns, entries bounded by 2^20. Throws InvalidInput or NoValue.

=head2 smith_normal_form(a, cols, diag)

Uses a as work space and writes min(rows, cols) nonnegative invariant factors into
diag, preserving its tail. Returns rank. Bounds and errors match Hermite form;
a short diag throws InvalidInput.

=head2 integer_kernel(a, cols, kernel)

Returns kernel dimension and writes a canonical row basis followed by zeros into
kernel (at least cols squared entries). Requires positive rows and cols with
rows + cols at most 8 and entries bounded by 2^20. Throws InvalidInput or NoValue.

=head2 solve_integer(a, cols, b, x)

Writes a canonical integer solution of A x = b into x, zeroing its tail. Uses the
kernel input bounds, b of length rows bounded by 2^20, and x of length at least
cols. Throws InvalidInput for arguments or NoValue for overflow or no solution.

=head2 Errors

Errors are Math::RiceMath::Expmath::Error objects with InvalidInput and NoValue
subclasses, Rust-compatible stringification, and kind, message, reason and name
accessors. Output buffers retain any prefix written before an error.

=head1 LICENSE

Copyright Kevin J. Rice.

Licensed under MIT OR Apache-2.0, at your option.

=cut
