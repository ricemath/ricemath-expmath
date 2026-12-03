package Math::RiceMath::Expmath;

use 5.020;
use strict;
use warnings;

use Exporter qw(import);

our $VERSION = '0.1.0';
use Math::RiceMath::Expmath::Error;
use Math::RiceMath::Expmath::Contfrac;
our @EXPORT_OK = qw(cf_terms convergents cf_value);
*cf_terms    = \&Math::RiceMath::Expmath::Contfrac::cf_terms;
*convergents = \&Math::RiceMath::Expmath::Contfrac::convergents;
*cf_value    = \&Math::RiceMath::Expmath::Contfrac::cf_value;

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

=head2 Errors

Errors are Math::RiceMath::Expmath::Error objects with InvalidInput and NoValue
subclasses, Rust-compatible stringification, and kind, message, reason and name
accessors. Output buffers retain any prefix written before an error.

=head1 LICENSE

Copyright Kevin J. Rice.

Licensed under MIT OR Apache-2.0, at your option.

=cut
