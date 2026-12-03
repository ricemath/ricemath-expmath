package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Fixture qw(rows check_value error_matches);
use Math::RiceMath::Expmath
    qw(lll_reduce hermite_normal_form smith_normal_form integer_kernel solve_integer);

sub execute {
    my ($r) = @_;
    my ( $c, @a ) = split /,/xms, $r->{args};
    my $f = $r->{function};
    return [ lll_reduce( \@a, $c ),          @a ] if $f eq 'lll_reduce';
    return [ hermite_normal_form( \@a, $c ), @a ] if $f eq 'hermite_normal_form';
    if ( $f eq 'smith_normal_form' ) {
        my $n = $c ? @a / $c : 0;
        $n = $c if $n > $c;
        $n-- if $r->{case} eq 'diag_short';
        my @d = (-1) x $n;
        return [ smith_normal_form( \@a, $c, \@d ), @d ];
    }
    my ( $n, $len ) = splice @a, 0, 2;
    my $end = $n * $c;
    $end = @a if $end > @a;
    my @matrix = splice @a, 0, $end;
    my @out    = (99) x $len;
    return [ integer_kernel( \@matrix, $c, \@out ), @out ] if $f eq 'integer_kernel';
    solve_integer( \@matrix, $c, \@a, \@out );
    return \@out;
}

# Given generated rows, when replayed, then exact results and Rust errors match.
my %counts;
for my $file ( 'fixtures/cases.tsv', 'fixtures/cases_f32.tsv', 'data/normal_forms.tsv',
    'data/kernel.tsv' )
{
    my %cache;
    for my $r ( @{ rows("$Bin/../../tests/$file") } ) {
        next if !Math::RiceMath::Expmath::Lll->can( $r->{function} );
        my $key = join q{:}, @{$r}{qw(function case args)};
        if ( !exists $cache{$key} ) {
            my $v = eval { execute($r) };
            $cache{$key} = [ $v, $@ ];
        }
        my ( $v, $e ) = @{ $cache{$key} };
        my $want = $r->{error};
        $want =~ s/\Ainvalid:/InvalidInput:/xms if defined $want;
        $want = 'NoValue'                       if defined $want && $want eq 'no_value';
        if    ( defined $want ) { ok( error_matches( $want, $e ), "$file $key error" ); }
        elsif ( exists $r->{o} ) {
            ok( !$e && check_value( $r, $v->[ $r->{index} ], 2**-52 ),
                "$file $key index $r->{index}" );
        }
        else { is( $e ? "$e" : $v, [ split /,/xms, $r->{result} ], "$file $key exact" ); }
        $counts{ $r->{function} }++;
    }
}
is( \%counts,
    {   lll_reduce          => 424,
        hermite_normal_form => 45,
        smith_normal_form   => 46,
        integer_kernel      => 34,
        solve_integer       => 64
    },
    '613 fixture rows replayed'
);

# Given identity, when reduced, then it stays unchanged with no swaps.
my @id = ( 1, 0, 0, 1 );
is( lll_reduce( \@id, 2 ), 0,              'identity swap count' );
is( \@id,                  [ 1, 0, 0, 1 ], 'identity unchanged' );

# Given a matrix and its row permutation, when HNF runs twice, then forms agree.
my @h        = ( 2,  4, 4, -6 );
my @permuted = ( 4, -6, 2,  4 );
my $rank     = hermite_normal_form( \@h, 2 );
is( hermite_normal_form( \@permuted, 2 ), $rank,      'HNF rank invariant' );
is( \@permuted,                           \@h,        'HNF row permutation invariant' );
is( hermite_normal_form( \@h, 2 ),        $rank,      'HNF idempotent rank' );
is( \@h,                                  \@permuted, 'HNF idempotent form' );

# Given a nonsingular matrix, when Smith runs, then invariant factors give its determinant.
my @s = ( 2, 4, 4, -6 );
my @d = (99) x 3;
is( smith_normal_form( \@s, 2, \@d ), 2,                     'Smith rank' );
is( $d[0] * $d[1],                    abs( 2 * -6 - 4 * 4 ), 'Smith determinant' );
is( $d[1] % $d[0],                    0,                     'Smith divisibility' );
is( $d[2],                            99,                    'Smith preserves output tail' );

# Given an underdetermined system, when kernel and solve run, then residuals vanish.
my @k = (99) x 6;
is( integer_kernel( [ 2, 3 ], 2, \@k ), 1,           'kernel dimension' );
is( 2 * $k[0] + 3 * $k[1],              0,           'kernel residual' );
is( [ @k[ 2 .. 5 ] ],                   [ (0) x 4 ], 'kernel tail zero' );
my @x = (99) x 4;
solve_integer( [ 2, 3 ], 2, [1], \@x );
is( 2 * $x[0] + 3 * $x[1], 1,        'solution residual' );
is( [ @x[ 2, 3 ] ],        [ 0, 0 ], 'solution tail zero' );
done_testing;
1;
