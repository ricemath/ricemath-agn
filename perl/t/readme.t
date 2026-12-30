use strict;
use warnings;
use Test::More;
use File::Temp qw(tempfile);
use FindBin    qw($Bin);
use lib "$Bin/lib";
use Support qw(repo_root slurp);

my $readme = slurp(repo_root() . '/perl/README.md');
like($readme, qr/\A<!-- user-page -->/, 'the page has the mark');
my ($code) = $readme =~ /^## Example\s+```perl\n(.*?)```\s+Output:\s+```text\n(?:.*?)```/ms;
my ($want) = $readme =~ /^## Example\s+```perl\n.*?```\s+Output:\s+```text\n(.*?)```/ms;
ok(length $code && length $want, 'the page has an example and its output');
my ($fh, $path) = tempfile(SUFFIX => '.pl', UNLINK => 1);
print {$fh} $code;
close $fh or die $!;
my $got = qx{"$^X" "-I$Bin/../lib" "$path"};
is($got, $want, 'the example gives the output of the page');
done_testing;
