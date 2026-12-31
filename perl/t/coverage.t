use strict;
use warnings;
use Test::More;
use File::Copy qw(copy);
use File::Path qw(make_path);
use File::Temp qw(tempdir);
use File::Spec;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Support qw(repo_root slurp header_names missing_functions);

plan skip_all => 'repository capi/ is not in the CPAN archive' if !-d repo_root() . '/capi';

my $perl_dir = repo_root() . '/perl';

my @names = header_names();
cmp_ok(scalar @names, '>', 0, 'the C header has functions');
is_deeply([missing_functions($perl_dir)], [], 'each function of the header is in perl/ or explained in perl/README.md');

sub copy_tree {
    my ($dir) = @_;
    for my $file ('README.md', 'lib/Math/RiceMath/Agn/Generated.pm', 'lib/Math/RiceMath/Agn/Settings.pm') {
        my $to = "$dir/$file";
        make_path((File::Spec->splitpath($to))[1]);
        copy("$perl_dir/$file", $to) or die "copy $file: $!";
    }
    return $dir;
}

# Given a copy of perl/ without one function, the test fails and names the function.
my $dir  = copy_tree(tempdir(CLEANUP => 1));
my $gen  = "$dir/lib/Math/RiceMath/Agn/Generated.pm";
my $text = slurp($gen);
$text =~ s/^    (eddington_luminosity_erg_s) => \{.*\n//m or die 'the spec line is missing';
my $gone = $1;
open my $out, '>', $gen or die $!;
print {$out} $text;
close $out or die $!;
my @missing = missing_functions($dir);
ok((grep { $_ eq $gone } @missing),          "the copy without $gone fails and names it");
ok((grep { $_ eq "${gone}_with" } @missing), 'the form _with of it is named too');

# "not written yet" is not a reason.
my $dir2   = copy_tree(tempdir(CLEANUP => 1));
my $readme = slurp("$dir2/README.md");
$readme =~ s/^(- `binned_density`: ).*$/$1not written yet/m or die 'the README line is missing';
open my $out2, '>', "$dir2/README.md" or die $!;
print {$out2} $readme;
close $out2 or die $!;
is_deeply([missing_functions($dir2)], ['binned_density'], '"not written yet" is no reason');

done_testing;
