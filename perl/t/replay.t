use strict;
use warnings;
use Test::More;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Support qw(repo_root slurp);
use Math::RiceMath::Agn;

plan skip_all => 'repository tests/data/ is not in the CPAN archive' if !-d repo_root() . '/tests/data';

my %spec  = %Math::RiceMath::Agn::Generated::SPEC;
my @files = sort glob(repo_root() . '/tests/data/*.tsv');
ok(scalar @files, 'reference data files found');

sub near {
    my ($got, $want) = @_;
    return abs($got - $want) <= 1e-12 * abs($want) + 1e-300;
}

# The slots of the settings that take the values of a calibration set.
my @slot = qw(alpha_ox_luv bolometric_lf cavity_power_radio constant_correction continuum_corrections
    density_oii fundamental_plane_mass gas_mass_halpha gas_mass_hbeta gas_mass_oiii irac_wedge lx_luv
    nii_maximum_starburst power_law_correction radius_luminosity_hbeta scaling_bulge_luminosity_k
    scaling_bulge_luminosity_v scaling_bulge_mass scaling_stellar_mass scaling_velocity_dispersion
    sii_seyfert_liner virial_civ virial_halpha virial_hbeta virial_mgii xray_correction_from_bol
    xray_correction_from_x xray_lf xray_mir);

sub settings_for {
    my ($set) = @_;
    for my $slot (@slot) {
        my $s = eval { Math::RiceMath::Agn::Settings->new->set_named($slot, $set) };
        return $s if $s;
    }
    return;
}

my ($rows, $skipped) = (0, 0);
for my $file (@files) {
    my @line = split /\n/, slurp($file);
    my $head = shift @line;
    next if $head !~ /\Afunction\tset\targs\tvalue\tgradient/;
    for my $n (0 .. $#line) {
        my ($name, $set, $args, $value, $gradient) = split /\t/, $line[$n];
        my $s   = $spec{$name} or next;
        my @arg = split /;/, $args;
        unshift @arg, $set if $s->{set_key};
        my %opt;
        if ($set ne '-' && !$s->{set_key}) {
            my $named = $s->{with} ? settings_for($set) : undef;
            if (!$named) { $skipped++; next }
            $opt{settings} = $named;
        }
        next if @arg != length($s->{kinds}) + $s->{set_key};
        my $got = eval { Math::RiceMath::Agn::_call($name, @arg, {%opt}) };
        if (!defined $got) {
            if (ref $@ && $@->kind eq 'UnknownSet') { $skipped++; next }
            die $@;
        }
        ok(near($got, $value), "$name row $n: value $got") or diag "want $value";
        my @want = split /;/, $gradient;
        if ($s->{forms} =~ /propagate/ && @want) {
            my $u = Math::RiceMath::Agn::_call($name, @arg, {%opt, std_dev => [(0) x @want]});
            ok(near($u->value, $value), "$name row $n: value from the uncertainty form");
            my @g   = @{$u->gradient};
            my $bad = grep { abs($g[$_] - $want[$_]) > 1e-9 * abs($want[$_]) + 1e-12 } 0 .. $#want;
            is($bad, 0, "$name row $n: gradient");
        }
        $rows++;
    }
}
cmp_ok($rows, '>', 0, 'rows replayed');
diag "replayed $rows rows, skipped $skipped";
done_testing;
