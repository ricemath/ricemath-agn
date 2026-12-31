use 5.020;
use strict;
use warnings;
use ExtUtils::MakeMaker;

WriteMakefile(
    NAME             => 'Math::RiceMath::Agn',
    VERSION_FROM     => 'lib/Math/RiceMath/Agn.pm',
    ABSTRACT         => 'Perl interface of the ricemath-agn C library',
    AUTHOR           => 'Kevin J. Rice <info@ricemath.com>',
    LICENSE          => 'mit',
    MIN_PERL_VERSION => '5.020',
    PREREQ_PM        => {'FFI::Platypus' => '2.00', 'FFI::CheckLib' => 0},
    TEST_REQUIRES    => {'Test::More'    => 0,      'CPAN::Meta'    => 0},
    META_MERGE       => {
        'meta-spec' => {version => 2},

        # MakeMaker merges this licence with LICENSE => 'mit'.
        license   => [qw(apache_2_0)],
        resources => {
            homepage   => 'https://ricemath.com',
            repository => {
                type => 'git',
                url  => 'https://github.com/ricemath/ricemath-agn.git',
                web  => 'https://github.com/ricemath/ricemath-agn',
            },
            bugtracker => {web => 'https://github.com/ricemath/ricemath-agn/issues'},
        },
    },
    test => {TESTS => 't/*.t'},
);
