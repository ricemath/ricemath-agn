use strict;
use warnings;
use Test::More;
use File::Temp qw(tempfile);
use FindBin    qw($Bin);
use lib "$Bin/lib";
use Support qw(repo_root slurp);
use Math::RiceMath::Agn;
use Math::RiceMath::Agn::Settings;

subtest 'repository config cases' => sub {
    plan skip_all => 'repository spec/ is not in the CPAN archive' if !-d repo_root() . '/spec';

    my @line = grep { length && !/\A#/ } split /\n/, slurp(repo_root() . '/spec/config_cases.tsv');
    ok(scalar @line, 'config cases found');

    sub unescape {
        my ($t) = @_;
        $t =~ s/\\n/\n/g;
        $t =~ s/\\r/\r/g;
        $t =~ s/\\t/\t/g;
        return $t;
    }

    for my $line (@line) {
        my ($id, $form, $text, $expect, $checks) = split /\t/, $line, 5;
        $text = unescape($text);
        my @want = split / /, $expect;
        my $s    = Math::RiceMath::Agn::Settings->new;
        my $base = $s;
        if ($want[0] eq 'ok') {
            my $n = $form eq 'yaml' ? $s->apply_yaml($text) : $s->apply_env_text($text);
            is($n, $want[1], "$id: applied");
        }
        else {
            eval { $form eq 'yaml' ? $s->apply_yaml($text) : $s->apply_env_text($text) };
            is(ref $@ && $@->kind, $want[1], "$id: error kind");
            is($@->line,           $want[2], "$id: error line");
        }
        for my $check (grep { length } split /;/, $checks // q{}) {
            my ($key, $vs) = split /=/, $check;
            my ($v,   $sd) = split / /, $vs;
            my @got = $base->get($key);
            ok(abs($got[0] - $v) <= 1e-14 * abs($v) && abs($got[1] - $sd) <= 1e-14 * abs($sd) + 1e-300, "$id: $key");
        }
    }

    done_testing;
};

# From a file, from variables, the default, as YAML, and a description.
my ($fh, $path) = tempfile(UNLINK => 1);
print {$fh} "agn:\n  constants.speed_of_light: 3e8\n";
close $fh or die $!;
is((Math::RiceMath::Agn::Settings->from_file($path)->get('constants.speed_of_light'))[0], 3e8, 'from a file');
eval { Math::RiceMath::Agn::Settings->from_file("$path.none") };
like("$@", qr/cannot read/, 'a missing file');

my $env = Math::RiceMath::Agn::Settings->from_env({RICEMATH_AGN_CONSTANTS__SPEED_OF_LIGHT => '3e8', PATH => '/usr/bin'});
is(($env->get('constants.speed_of_light'))[0], 3e8, 'from variables');

my $own = Math::RiceMath::Agn::Settings->new->set('constants.speed_of_light', 3e8);
Math::RiceMath::Agn::Settings::set_default($own);
is(Math::RiceMath::Agn::eddington_luminosity_erg_s(1e8) != 0, 1, 'a call with the set default');
my $plain = Math::RiceMath::Agn::eddington_luminosity_erg_s(1e8, {settings => Math::RiceMath::Agn::Settings->new});
isnt(Math::RiceMath::Agn::eddington_luminosity_erg_s(1e8), $plain, 'the default changes the result');
Math::RiceMath::Agn::Settings::set_default(Math::RiceMath::Agn::Settings->new);

my $yaml = $env->yaml;
like($yaml, qr/\Aagn:/, 'YAML starts with the section');
my $again = Math::RiceMath::Agn::Settings->new;
$again->apply_yaml($yaml);
is($again->fingerprint, $env->fingerprint, 'the YAML gives the same settings');
my @info = $env->describe;
ok(scalar @info && length $info[0]{key} && length $info[0]{citation}, 'describe');
done_testing;
