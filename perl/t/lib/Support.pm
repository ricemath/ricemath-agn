package Support;

# Helpers of the tests: the repository root, the C header names and the coverage rule.

use strict;
use warnings;
use Cwd            qw(abs_path);
use File::Basename qw(dirname);
use File::Spec;
use Exporter 'import';

our @EXPORT_OK = qw(repo_root slurp header_names missing_functions generated_specs);

sub repo_root {
    return abs_path(File::Spec->catdir(dirname(__FILE__), ('..') x 3));
}

sub slurp {
    my ($path) = @_;
    open my $fh, '<:encoding(UTF-8)', $path or die "cannot read $path: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh or die "cannot close $path: $!";
    return $text;
}

# The names of all functions of the C header, without the prefix rm_agn_.
sub header_names {
    my $text  = slurp(repo_root() . '/capi/include/ricemath_agn.h');
    my @names = $text =~ /^int32_t rm_agn_(\w+)\(/gm;
    die 'no function found in the C header' if !@names;
    return @names;
}

# The specs that a copy of the folder perl/ has: name => forms text.
sub generated_specs {
    my ($perl_dir) = @_;
    my $text = slurp("$perl_dir/lib/Math/RiceMath/Agn/Generated.pm");
    my %spec;
    while ($text =~ /^    (\w+) => \{ .*?with => (\d).*?forms => '([^']*)'/mg) {
        $spec{$1} = {with => $2, forms => $3};
    }
    return %spec;
}

# The header functions that a copy of the folder perl/ does not have and does not explain.
sub missing_functions {
    my ($perl_dir) = @_;
    my %spec       = generated_specs($perl_dir);
    my $readme     = slurp("$perl_dir/README.md");
    my $settings   = slurp("$perl_dir/lib/Math/RiceMath/Agn/Settings.pm");
    my @missing;
    for my $name (header_names()) {
        next if $spec{$name};
        if ($name =~ /\Asettings_/) {
            next if index($settings, "'$name'") >= 0;
        }
        elsif ($name =~ /\A(.+)_(with|u|propagate)\z/ && $spec{$1}) {
            my ($base, $form) = ($1, $2);
            next if $form eq 'with' && $spec{$base}{with};
            next if $form ne 'with' && $spec{$base}{forms} =~ /\bpropagate\b/;
        }
        next if $readme =~ /^- `\Q$name\E`: (.{12,})$/m && $1 !~ /not written yet/i;
        push @missing, $name;
    }
    return @missing;
}

1;
