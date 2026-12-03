package Math::RiceMath::Expmath::Identify;
use 5.020;
use strict;
use warnings;
use Exporter                      qw(import);
use Math::RiceMath::Expmath::Pslq qw(pslq);
our @EXPORT_OK = qw(find_poly identify_linear);

sub find_poly {
    my ( $x, $max_coeff, $max_iter, $coeffs ) = @_;
    $x = Math::RiceMath::Expmath::Pslq::_f($x);
    Math::RiceMath::Expmath::Pslq::_finite( "x", $x );
    my $n = @{$coeffs};
    Math::RiceMath::Expmath::Pslq::_invalid( "coeffs", "must have 2 to 8 entries" )
        if $n < 2 || $n > 8;
    Math::RiceMath::Expmath::Pslq::_invalid( "max_coeff", "must be at least 1" ) if $max_coeff < 1;
    my @v = (1.0);
    for my $k ( 1 .. $n - 1 ) { push @v, Math::RiceMath::Expmath::Pslq::_f( $v[-1] * $x ); }
    pslq( \@v, $max_coeff, $max_iter, $coeffs );
    my ($last) = grep { $_ != 0 } reverse @{$coeffs};
    @{$coeffs} = map { -$_ } @{$coeffs} if defined $last && $last < 0;
    return;
}

sub identify_linear {
    my ( $x, $basis, $max_coeff, $max_iter, $coeffs ) = @_;
    $x = Math::RiceMath::Expmath::Pslq::_f($x);
    Math::RiceMath::Expmath::Pslq::_finite( "x", $x );
    Math::RiceMath::Expmath::Pslq::_invalid( "basis", "must have 1 to 7 entries" )
        if @{$basis} < 1 || @{$basis} > 7;
    my @basis = map { Math::RiceMath::Expmath::Pslq::_f($_) } @{$basis};
    for my $v (@basis) { Math::RiceMath::Expmath::Pslq::_finite( "basis", $v ); }
    Math::RiceMath::Expmath::Pslq::_invalid( "coeffs", "must have one entry per term" )
        if @{$coeffs} != @basis + 1;
    Math::RiceMath::Expmath::Pslq::_invalid( "max_coeff", "must be at least 1" ) if $max_coeff < 1;
    pslq( [ $x, @basis ], $max_coeff, $max_iter, $coeffs );
    Math::RiceMath::Expmath::Pslq::_no_value("the relation does not involve x")
        if $coeffs->[0] == 0;
    return;
}
1;
__END__
=head1 NAME

Math::RiceMath::Expmath::Identify - Polynomial and linear recognition

=head1 DESCRIPTION

C<find_poly(x, max_coeff, max_iter, coeffs)> writes coefficients in increasing
powers for 2..8 output entries, with the last nonzero coefficient positive.
C<identify_linear(x, basis, max_coeff, max_iter, coeffs)> writes a relation
C<c0*x + sum(ci*basis[i-1]) = 0> with c0 positive, using 1..7 finite basis values.
Output length equals basis length plus one. Both return nothing and throw
InvalidInput or NoValue. Results at double precision are candidates, not proofs.

=cut
