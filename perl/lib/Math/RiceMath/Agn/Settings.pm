package Math::RiceMath::Agn::Settings;

# The settings of the library. The C library keeps and checks the values and parses the text.

use strict;
use warnings;
use Carp qw(croak);
use Math::RiceMath::Agn::Lib;

our $VERSION = '0.1.0';

my $default;

sub _call {
    my ($name, $types, @arg) = @_;
    my $detail = Math::RiceMath::Agn::Lib::buffer(56);
    my $status = Math::RiceMath::Agn::Lib::function($name, @{$types}, 'opaque')->(@arg, $detail->ptr);
    return ($status, $detail);
}

sub _ok {
    my ($status, $detail) = @_;
    Math::RiceMath::Agn::Lib::fail($status, $detail) if $status != 0;
    return 1;
}

sub _bytes {
    my ($text) = @_;
    utf8::encode($text) if utf8::is_utf8($text);
    return $text;
}

sub new {
    my ($class) = @_;
    my $size = Math::RiceMath::Agn::Lib::buffer(8);
    _ok(_call('settings_size', ['opaque'], $size->ptr));
    my ($bytes) = unpack 'Q', $size->read;
    my $align   = Math::RiceMath::Agn::Lib::buffer(8);
    _ok(_call('settings_align', ['opaque'], $align->ptr));
    my ($need) = unpack 'Q', $align->read;
    croak "Math::RiceMath::Agn::Settings: the block needs alignment $need" if $need > 16;
    my $self = bless {block => Math::RiceMath::Agn::Lib::buffer($bytes)}, $class;
    _ok(_call('settings_default', ['opaque'], $self->{block}->ptr));
    return $self;
}

sub ptr { return $_[0]{block}->ptr }

sub apply_yaml {
    my ($self, $text) = @_;
    return $self->_apply('settings_apply_yaml', $text);
}

sub apply_env_text {
    my ($self, $text) = @_;
    return $self->_apply('settings_apply_env_text', $text);
}

sub _apply {
    my ($self, $name, $text) = @_;
    my $bytes   = _bytes($text);
    my $applied = Math::RiceMath::Agn::Lib::buffer(8);
    _ok(_call($name, ['opaque', 'string', 'size_t', 'opaque'], $self->ptr, $bytes, length $bytes, $applied->ptr));
    my ($count) = unpack 'Q', $applied->read;
    return $count;
}

sub from_file {
    my ($class, $path) = @_;
    open my $fh, '<:raw', $path or croak "Math::RiceMath::Agn::Settings: cannot read $path: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh or croak "Math::RiceMath::Agn::Settings: cannot close $path: $!";
    my $self = $class->new;
    $self->apply_yaml($text);
    return $self;
}

sub from_env {
    my ($class, $env) = @_;
    $env //= \%ENV;
    my $self = $class->new;
    for my $name (sort grep { /\ARICEMATH_AGN_/ } keys %{$env}) {
        my ($n, $v) = (_bytes($name), _bytes($env->{$name}));
        my $out = Math::RiceMath::Agn::Lib::buffer(4);
        _ok(
            _call(
                'settings_apply_env_var', ['opaque', 'string', 'size_t', 'string', 'size_t', 'opaque'],
                $self->ptr, $n, length $n, $v, length $v, $out->ptr
            )
        );
    }
    return $self;
}

sub get {
    my ($self, $key) = @_;
    my $k   = _bytes($key);
    my $out = Math::RiceMath::Agn::Lib::buffer(16);
    _ok(_call('settings_get', ['opaque', 'string', 'size_t', 'opaque'], $self->ptr, $k, length $k, $out->ptr));
    return unpack 'd d', $out->read;
}

sub set {
    my ($self, $key, $value, $std_dev) = @_;
    my $k = _bytes($key);
    _ok(
        _call(
            'settings_set', ['opaque', 'string', 'size_t', 'double', 'double'],
            $self->ptr,     $k, length $k, $value, $std_dev // 0.0
        )
    );
    return $self;
}

sub set_fraction {
    my ($self, $key, $num, $den) = @_;
    my $k = _bytes($key);
    _ok(_call('settings_set_fraction', ['opaque', 'string', 'size_t', 'sint64', 'sint64'], $self->ptr, $k, length $k, $num, $den)
    );
    return $self;
}

# Takes the values of a calibration set for a slot of the settings.
sub set_named {
    my ($self, $slot, $set_key) = @_;
    my ($k, $v) = (_bytes($slot), _bytes($set_key));
    _ok(_call('settings_set_named', ['opaque', 'string', 'size_t', 'string', 'size_t'], $self->ptr, $k, length $k, $v, length $v)
    );
    return $self;
}

sub yaml {
    my ($self) = @_;
    my $need   = Math::RiceMath::Agn::Lib::buffer(8);
    my $probe  = Math::RiceMath::Agn::Lib::buffer(1);
    my ($status, $detail) =
        _call('settings_yaml', ['opaque', 'opaque', 'size_t', 'opaque'], $self->ptr, $probe->ptr, 0, $need->ptr);
    _ok($status, $detail) if $status != 0 && $status != 5;
    my ($size) = unpack 'Q', $need->read;
    my $buf    = Math::RiceMath::Agn::Lib::buffer($size);
    _ok(_call('settings_yaml', ['opaque', 'opaque', 'size_t', 'opaque'], $self->ptr, $buf->ptr, $size, $need->ptr));
    my $text = $buf->read;
    $text =~ s/\0.*\z//s;
    return $text;
}

sub fingerprint {
    my ($self) = @_;
    my $out = Math::RiceMath::Agn::Lib::buffer(8);
    _ok(_call('settings_fingerprint', ['opaque', 'opaque'], $self->ptr, $out->ptr));
    return unpack 'Q', $out->read;
}

sub validate {
    my ($self) = @_;
    return _ok(_call('settings_validate', ['opaque'], $self->ptr));
}

# A list of hash references: key, unit, citation, locator, text, exact.
sub describe {
    my ($self) = @_;
    my $count = Math::RiceMath::Agn::Lib::buffer(8);
    _ok(_call('settings_info_count', ['opaque'], $count->ptr));
    my ($n) = unpack 'Q', $count->read;
    my @list;
    for my $index (0 .. $n - 1) {
        my $info = Math::RiceMath::Agn::Lib::buffer(88);
        _ok(_call('settings_info', ['size_t', 'opaque'], $index, $info->ptr));
        my @f = unpack 'Q10 l', $info->read;
        my %row;
        @row{qw(key unit citation locator text)} = map { Math::RiceMath::Agn::Lib::text_at($f[2 * $_], $f[2 * $_ + 1]) } 0 .. 4;
        $row{exact} = $f[-1];
        push @list, \%row;
    }
    return @list;
}

sub defaults { return __PACKAGE__->new }

sub set_default {
    my ($settings) = @_;
    $default = $settings;
    return $settings;
}

sub current {
    $default //= __PACKAGE__->new;
    return $default;
}

1;

=head1 NAME

Math::RiceMath::Agn::Settings - ricemath-agn Perl binding

=head1 DESCRIPTION

See the distribution README for calls, settings and errors.

=cut
