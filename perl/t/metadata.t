use strict;
use warnings;
use Test::More;
use CPAN::Meta;
use version ();
use FindBin qw($Bin);

# Given an unpacked archive, its generated metadata describes the shipped version and licences.
plan skip_all => 'META.json is generated when the archive is made' if !-f "$Bin/../META.json";
my $meta = CPAN::Meta->load_file("$Bin/../META.json");
is($meta->name, 'Math-RiceMath-Agn', 'distribution name');
open my $module, '<', "$Bin/../lib/Math/RiceMath/Agn.pm" or die $!;
my $body = do { local $/ = undef; <$module> };
close $module or die $!;
my ($version) = $body =~ /our \$VERSION = '([^']+)'/;
is(version->parse($meta->version)->normal, version->parse($version)->normal, 'archive and module version agree');
is_deeply([$meta->license], [qw(mit apache_2_0)],                  'both licence choices');
is_deeply([$meta->authors], ['Kevin J. Rice <info@ricemath.com>'], 'author');
my $resources = $meta->resources;
is($resources->{homepage},        'https://ricemath.com',                            'homepage');
is($resources->{repository}{web}, 'https://github.com/ricemath/ricemath-agn',        'repository');
is($resources->{bugtracker}{web}, 'https://github.com/ricemath/ricemath-agn/issues', 'bugs');
my $requires = $meta->effective_prereqs->requirements_for('runtime', 'requires');
ok($requires->accepts_module('perl', '5.020'),             'supports Perl 5.20');
ok(!$requires->accepts_module('FFI::Platypus', '1.00'),    'needs Platypus 2');
ok(exists $requires->as_string_hash->{'FFI::CheckLib'},    'declares system discovery dependency');
ok(!exists $requires->as_string_hash->{'Alien::RiceMath'}, 'Alien is optional');
done_testing;
