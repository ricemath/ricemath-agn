use strict;
use warnings;
use Test::More;
use FindBin qw($Bin);
use Math::RiceMath::Agn::Lib;

# Given no library, loading the public module produces one actionable error.
{
    local $ENV{RICEMATH_CAPI_LIB} = q{};
    no warnings 'redefine';
    local *Math::RiceMath::Agn::Lib::_alien_candidates = sub { return };
    local *Math::RiceMath::Agn::Lib::_system_candidates = sub { return };
    local *Math::RiceMath::Agn::Lib::_repository_candidates = sub { return };
    eval { require Math::RiceMath::Agn };
    my $error = "$@";
    like($error, qr/install the ricemath-agn-capi/, 'error names the C package');
    like($error, qr/FFI::Platypus.*FFI::CheckLib.*Alien::RiceMath/s, 'error names Perl packages');
    like($error, qr/set RICEMATH_CAPI_LIB/, 'error names the variable');
    is(scalar(() = $error =~ /Math::RiceMath::Agn: install/g), 1, 'one loader error');
}

# Given discovery sources, candidates are tried in priority order, with lazy fallback.
for my $winner (qw(variable alien system repository)) {
    my @called;
    my $path = "$Bin/loader.t";
    local $ENV{RICEMATH_CAPI_LIB} = $winner eq 'variable' ? $path : q{};
    no warnings 'redefine';
    local *Math::RiceMath::Agn::Lib::_alien_candidates = sub {
        push @called, 'alien'; return $winner eq 'alien' ? $path : ();
    };
    local *Math::RiceMath::Agn::Lib::_system_candidates = sub {
        push @called, 'system'; return $winner eq 'system' ? $path : ();
    };
    local *Math::RiceMath::Agn::Lib::_repository_candidates = sub {
        push @called, 'repository'; return $winner eq 'repository' ? $path : ();
    };
    local *FFI::Platypus::new = sub { die "selected $winner\n" };
    eval { Math::RiceMath::Agn::Lib::ffi() };
    like("$@", qr/set RICEMATH_CAPI_LIB/, "$winner: an unloadable file gives the actionable error");
    is_deeply(\@called, [qw(alien system repository)], "$winner: falls through to repository");
}
my @names = Math::RiceMath::Agn::Lib::_repository_candidates();
for my $name (qw(libricemath_agn_capi.so libricemath_agn_capi.dylib ricemath_agn_capi.dll)) {
    ok((grep { /\Q$name\E\z/ } @names), "repository discovery includes $name");
}
done_testing;
