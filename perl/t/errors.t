use strict;
use warnings;
use Test::More;
use Math::RiceMath::Agn;

my %spec = %Math::RiceMath::Agn::Generated::SPEC;
ok(scalar keys %spec, 'functions are generated');

# One invalid input for each function: all number inputs are NaN (then below zero, then huge).
for my $name (sort keys %spec) {
    my $s    = $spec{$name};
    my $kind = $s->{kinds};
    my $err;
    for my $bad (9**9**9 / 9**9**9, -1e300, 1e300) {
        my @arg = map { substr($kind, $_, 1) eq 'd' ? $bad : 0 } 0 .. length($kind) - 1;
        unshift @arg, 'no_such_set' if $s->{set_key};
        my $got = eval { Math::RiceMath::Agn::_call($name, @arg) };
        $err = $@;
        last if ref $err;
    }
    ok(ref $err && $err->isa('Math::RiceMath::Agn::Error'), "$name: an invalid input gives an error object")
        or next;
    ok(length $err->kind,                                   "$name: the error has a kind");
    ok(length $err->argument || $err->kind eq 'UnknownSet', "$name: the error names the argument");
}

# The process does not stop: a call after an error works.
eval { Math::RiceMath::Agn::eddington_luminosity_erg_s(-1) };
is($@->kind,     'OutOfRange', 'kind');
is($@->argument, 'mass_msun',  'argument');
like("$@", qr/OutOfRange/, 'the object prints');
cmp_ok(Math::RiceMath::Agn::eddington_luminosity_erg_s(1e8), '>', 1e46, 'works after an error');

# A bad standard deviation.
eval { Math::RiceMath::Agn::eddington_luminosity_erg_s(1e8, {std_dev => [-1]}) };
is($@->kind, 'BadStdDev', 'negative std_dev');
done_testing;
