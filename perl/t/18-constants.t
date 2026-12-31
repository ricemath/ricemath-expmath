package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use File::Spec;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Fixture                 qw(rows check_value error_matches);
use Math::RiceMath::Expmath qw(constant_dd);

# Given generated constant rows, when split, then both components match the oracle bits.
my $count = 0;
for my $row ( @{ rows( File::Spec->catfile( $Bin, 'fixtures', 'cases.tsv' ) ) } ) {
    next if $row->{function} ne 'constant_dd';
    my @got = constant_dd( $row->{args} );
    is( scalar @got, 2, 'two components' );
    ok( check_value( $row, $got[ $row->{index} ], 0 ), "$row->{case} component $row->{index}" );
    $count++;
}
is( $count, 24, 'all twelve pairs replayed' );

# Given invalid codes, when requested, then the argument is identified.
for my $code ( undef, -1, 12, 1.5, 'Pi', 'nan', 'inf', q{} ) {
    ok( error_matches( 'InvalidInput:c', dies { constant_dd($code) } ), 'invalid constant code' );
}
done_testing;
1;
