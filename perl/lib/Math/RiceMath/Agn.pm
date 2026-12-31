package Math::RiceMath::Agn;

# Functions of the ricemath-agn C library. The functions themselves are in
# Math::RiceMath::Agn::Generated (written by tools/gen_perl.py from the C header).

use strict;
use warnings;
use Carp qw(croak);
use Exporter 'import';
use Math::RiceMath::Agn::Lib;
use Math::RiceMath::Agn::Settings;
use Math::RiceMath::Agn::Uncertain;
use Math::RiceMath::Agn::Generated;

our $VERSION = '0.1.0';

Math::RiceMath::Agn::Lib::ffi();

our @EXPORT_OK   = (@Math::RiceMath::Agn::Generated::EXPORT_OK, keys %Math::RiceMath::Agn::Generated::CONSTANT);
our %EXPORT_TAGS = (all => \@EXPORT_OK);

for my $name (keys %Math::RiceMath::Agn::Generated::CONSTANT) {
    my $value = $Math::RiceMath::Agn::Generated::CONSTANT{$name};
    no strict 'refs';    ## no critic (ProhibitNoStrict)
    *{__PACKAGE__ . "::$name"} = sub () { $value };
}
for my $name (@Math::RiceMath::Agn::Generated::EXPORT_OK) {
    no strict 'refs';    ## no critic (ProhibitNoStrict)
    *{__PACKAGE__ . "::$name"} = \&{"Math::RiceMath::Agn::Generated::$name"};
}

sub _is_pair { return ref($_[0]) eq 'ARRAY' }

# The one entry of each generated function: ( name, [set_key,] inputs..., [ \%options ] ).
sub _call {
    my ($name, @arg) = @_;
    my $spec = $Math::RiceMath::Agn::Generated::SPEC{$name} or croak "unknown function $name";
    my $opt  = (@arg && ref $arg[-1] eq 'HASH') ? pop @arg   : {};
    my $key  = $spec->{set_key}                 ? shift @arg : undef;
    my @kind = split //, $spec->{kinds};
    croak "$name: expected " . scalar(@kind) . ' inputs, got ' . scalar(@arg) if @arg != @kind;
    my $settings  = $opt->{settings} // Math::RiceMath::Agn::Settings::current();
    my $sd        = $opt->{std_dev};
    my $uncertain = defined $sd || defined $opt->{correlation} || grep { _is_pair($_) } @arg;
    return _plain($name, $spec, $key, $settings, \@kind, \@arg) if !$uncertain;
    croak "$name has no form with uncertainty"                  if $spec->{forms} !~ /\bpropagate\b/;
    return _propagate($name, $spec, $key, $settings, \@kind, \@arg, $sd, $opt->{correlation});
}

sub _head {
    my ($spec, $key, $settings) = @_;
    my (@type, @value, @hold);
    if ($spec->{with}) {
        push @type,  'opaque';
        push @value, $settings->ptr;
    }
    if ($spec->{set_key}) {
        my $bytes = $key // croak 'a set key is needed';
        utf8::encode($bytes) if utf8::is_utf8($bytes);
        push @type,  'string', 'size_t';
        push @value, $bytes,   length $bytes;
    }
    return (\@type, \@value);
}

sub _plain {
    my ($name, $spec, $key, $settings, $kind, $arg) = @_;
    my ($type, $value) = _head($spec, $key, $settings);
    for my $i (0 .. $#{$kind}) {
        push @{$type},  $kind->[$i] eq 'd' ? 'double'         : 'sint32';
        push @{$value}, $kind->[$i] eq 'd' ? 0.0 + $arg->[$i] : int $arg->[$i];
    }
    my $out    = Math::RiceMath::Agn::Lib::buffer(8);
    my $detail = Math::RiceMath::Agn::Lib::buffer(56);
    my $status = Math::RiceMath::Agn::Lib::function($name . ($spec->{with} ? '_with' : q{}), @{$type}, 'opaque', 'opaque')
        ->(@{$value}, $out->ptr, $detail->ptr);
    Math::RiceMath::Agn::Lib::fail($status, $detail) if $status != 0;
    return unpack('d', $out->read)                   if $spec->{out} eq 'd';
    my $int = unpack 'l', $out->read;
    return $spec->{out} eq 'bool' ? ($int ? 1 : 0) : $int;
}

sub _propagate {
    my ($name,   $spec, $key, $settings, $kind, $arg, $sd, $corr) = @_;
    my ($type,   $value) = _head($spec, $key, $settings);
    my (@values, @sds);
    my $n_double = 0;
    for my $i (0 .. $#{$kind}) {
        if ($kind->[$i] eq 'd') {
            my ($v, $s) = _pair($arg->[$i], $sd ? $sd->[$n_double] : undef);
            push @values, $v;
            push @sds,    $s;
            $n_double++;
        }
        else {
            push @{$type},  'sint32';
            push @{$value}, int $arg->[$i];
        }
    }
    croak "$name: std_dev needs one number for each number input" if $sd && @{$sd} != $n_double;
    my $vbuf = Math::RiceMath::Agn::Lib::pack_doubles(@values);
    my $sbuf = Math::RiceMath::Agn::Lib::pack_doubles(@sds);
    my $cbuf;
    if ($corr) {
        croak "$name: correlation is $n_double by $n_double" if @{$corr} != $n_double;
        $cbuf = Math::RiceMath::Agn::Lib::pack_doubles(map { @{$_} } @{$corr});
    }
    my $out    = Math::RiceMath::Agn::Lib::buffer(40);
    my $grad   = Math::RiceMath::Agn::Lib::buffer(8 * $n_double);
    my $detail = Math::RiceMath::Agn::Lib::buffer(56);
    my $status = Math::RiceMath::Agn::Lib::function($name . '_propagate', @{$type}, ('opaque') x 6)
        ->(@{$value}, $vbuf->ptr, $sbuf->ptr, $cbuf ? $cbuf->ptr : undef, $out->ptr, $grad->ptr, $detail->ptr);
    Math::RiceMath::Agn::Lib::fail($status, $detail) if $status != 0;
    my ($v, $s, $w, undef, $wp, $wl) = unpack 'd d l x4 Q Q', $out->read;
    my @g       = unpack 'd*', substr $grad->read, 0, 8 * $n_double;
    my @warning = (undef, 'near_limit', 'outside_calibration');
    return Math::RiceMath::Agn::Uncertain->new(
        value         => $v,
        std_dev       => $s,
        gradient      => \@g,
        warning       => $warning[$w],
        warning_input => Math::RiceMath::Agn::Lib::text_at($wp, $wl),
    );
}

sub _pair {
    my ($x, $sd) = @_;
    return (0.0 + $x->[0], 0.0 + ($x->[1] // 0)) if _is_pair($x);
    return (0.0 + $x,      0.0 + ($sd     // 0));
}

1;

=head1 NAME

Math::RiceMath::Agn - ricemath-agn Perl binding

=head1 DESCRIPTION

See the distribution README for calls, settings and errors.

=cut
