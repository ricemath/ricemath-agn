package Math::RiceMath::Agn::Lib;

# The one place that opens the C library and gives raw buffers.

use strict;
use warnings;
use Carp           qw(croak);
use File::Basename qw(dirname);
use File::Spec;
use FFI::Platypus 2.00;
use FFI::CheckLib         qw(find_lib);
use FFI::Platypus::Buffer qw(scalar_to_buffer buffer_to_scalar);
use FFI::Platypus::Memory qw(calloc free);
use Math::RiceMath::Agn::Error;
use Math::RiceMath::Agn::Buffer;

our $VERSION = '0.1.0';

my $ffi;
my %function;

sub _alien_candidates {
    return if !eval { require Alien::RiceMath; 1 };
    my @paths = eval { Alien::RiceMath->dynamic_libs };
    return @paths;
}

sub _system_candidates {
    return find_lib(lib => 'ricemath_agn_capi');
}

sub _repository_candidates {
    my @found;
    my $root = File::Spec->catdir(dirname($INC{'Math/RiceMath/Agn/Lib.pm'}), ('..') x 5);
    for my $profile (qw(release debug)) {
        for my $name (qw(libricemath_agn_capi.so libricemath_agn_capi.dylib ricemath_agn_capi.dll libricemath_agn_capi.dll)) {
            push @found, File::Spec->catfile($root, 'target', $profile, $name);
            push @found, File::Spec->catfile($root, '..', 'target', $profile, $name);
        }
    }
    return @found;
}

sub ffi {
    return $ffi if $ffi;
    my @sources =
        (sub { return $ENV{RICEMATH_CAPI_LIB} // q{} }, \&_alien_candidates, \&_system_candidates, \&_repository_candidates,);
    for my $source (@sources) {
        for my $path ($source->()) {
            next if !defined $path || !-f $path;
            my $loaded = eval { FFI::Platypus->new(api => 2, lib => $path) };
            next if !$loaded || !eval { $loaded->function('rm_agn_settings_size', ['opaque', 'opaque'] => 'sint32'); 1 };
            $ffi = $loaded;
            return $ffi;
        }
    }
    croak 'Math::RiceMath::Agn: install the ricemath-agn-capi shared C library and '
        . 'FFI::Platypus / FFI::CheckLib Perl packages (optionally Alien::RiceMath); '
        . 'set RICEMATH_CAPI_LIB to the full path of the shared library';
}

# Gives a function of the C library; $types lists the Platypus types of the arguments.
sub function {
    my ($name, @types) = @_;
    my $key = join q{ }, $name, @types;
    return $function{$key} //= ffi()->function("rm_agn_$name" => \@types => 'sint32');
}

# A zero-filled block of memory that is freed with the object.
sub buffer {
    my ($size) = @_;
    my $ptr = calloc(1, $size + 16);
    croak 'out of memory' if !$ptr;
    return bless {ptr => $ptr, size => $size}, 'Math::RiceMath::Agn::Buffer';
}

sub text_at {
    my ($ptr, $length) = @_;
    return q{} if !$ptr || !$length;
    return buffer_to_scalar($ptr, $length);
}

sub pack_doubles {
    my (@value) = @_;
    my $buf = buffer(8 * (@value + 1));
    $buf->write(pack 'd*', @value);
    return $buf;
}

# Throws the error object that a detail block describes.
sub fail {
    my ($status, $detail) = @_;
    my ($kind, $arg, $arg_len, $why, $why_len, $line, $start, $end) = unpack 'l x4 Q Q Q Q L L L', $detail->read;
    require Math::RiceMath::Agn::Generated;
    die Math::RiceMath::Agn::Error->new(
        kind     => $Math::RiceMath::Agn::Generated::STATUS_KIND{$status} // "Status$status",
        status   => $status,
        argument => text_at($arg, $arg_len),
        reason   => text_at($why, $why_len),
        line     => $line,
        start    => $start,
        end      => $end,
    );
}

1;

=head1 NAME

Math::RiceMath::Agn::Lib - ricemath-agn Perl binding

=head1 DESCRIPTION

See the distribution README for calls, settings and errors.

=cut
