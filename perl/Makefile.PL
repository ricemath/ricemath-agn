use strict;
use warnings;
use ExtUtils::MakeMaker;

WriteMakefile(
    NAME             => 'Math::RiceMath::Agn',
    VERSION_FROM     => 'lib/Math/RiceMath/Agn.pm',
    ABSTRACT         => 'Perl interface of the ricemath-agn C library',
    LICENSE          => 'perl_5',
    MIN_PERL_VERSION => '5.020',
    PREREQ_PM        => {'FFI::Platypus' => '2.00', 'Test::More' => 0},
    TEST_REQUIRES    => {'Test::More'    => 0},
    test             => {TESTS           => 't/*.t'},
);
