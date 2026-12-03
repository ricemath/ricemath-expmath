package main;

use 5.020;
use strict;
use warnings;

use Test2::V0;
use Carp           qw(croak);
use Cwd            qw(abs_path);
use File::Basename qw(dirname);
use File::Find     qw(find);
use File::Spec;

my $dist = abs_path( File::Spec->catdir( dirname(__FILE__), '..' ) );

sub read_text {
    my ($path) = @_;
    open my $handle, '<', $path or croak "Cannot read $path: $!";
    local $/ = undef;
    my $text = <$handle>;
    close $handle or croak "Cannot close $path: $!";
    return $text;
}

# Given the dist, when its manifest is read, then it lists exactly the dist files.
my @manifest = split /\n/xms, read_text( File::Spec->catfile( $dist, 'MANIFEST' ) );
my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            push @files, File::Spec->abs2rel( $File::Find::name, $dist );
            return;
        },
    },
    $dist
);
is( [ sort @manifest ], [ sort @files ], 'MANIFEST lists every dist file exactly once' );
for my $file (@manifest) {
    ok( -f File::Spec->catfile( $dist, $file ), "Manifest file exists: $file" );
}

# Given the module, when loaded, then its version matches the Rust package version.
require Math::RiceMath::Expmath;
pass('Math::RiceMath::Expmath loads');
my $cargo = read_text( File::Spec->catfile( $dist, '..', 'Cargo.toml' ) );
my ($version) = $cargo =~ /^version\s*=\s*"([^"]+)"/xms;
ok( defined $version, 'Cargo package version exists' );
is( $Math::RiceMath::Expmath::VERSION, $version, 'Perl and Cargo versions match' );

done_testing;

1;
