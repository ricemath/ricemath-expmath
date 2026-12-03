use 5.020;
use strict;
use warnings;

use ExtUtils::MakeMaker;

WriteMakefile(
    NAME             => 'Math::RiceMath::Expmath',
    VERSION_FROM     => 'lib/Math/RiceMath/Expmath.pm',
    ABSTRACT_FROM    => 'lib/Math/RiceMath/Expmath.pm',
    MIN_PERL_VERSION => '5.020',
    PREREQ_PM        => {},
    TEST_REQUIRES    => { 'Test2::V0' => 0 },
    LICENSE          => 'mit',
    META_MERGE       => { license => [qw(mit apache_2_0)] },
);
