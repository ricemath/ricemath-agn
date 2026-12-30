package Math::RiceMath::Agn::Lib;

# The one place that opens the C library and gives raw buffers.

use strict;
use warnings;
use Carp           qw(croak);
use File::Basename qw(dirname);
use File::Spec;
use FFI::Platypus 2.00;
use FFI::Platypus::Buffer qw(scalar_to_buffer buffer_to_scalar);
use FFI::Platypus::Memory qw(calloc free);
use Math::RiceMath::Agn::Error;
use Math::RiceMath::Agn::Buffer;

our $VERSION = '0.001';

my $ffi;
my %function;

sub _candidates {
    my @found;
    push @found, $ENV{RICEMATH_CAPI_LIB} if length($ENV{RICEMATH_CAPI_LIB} // q{});
    my $root = File::Spec->catdir(dirname($INC{'Math/RiceMath/Agn/Lib.pm'}), ('..') x 5);
    for my $profile (qw(release debug)) {
        push @found, File::Spec->catfile($root, 'target', $profile, 'libricemath_agn_capi.so');
        push @found, File::Spec->catfile($root, '..', 'target', $profile, 'libricemath_agn_capi.so');
    }
    return @found;
}

sub ffi {
    return $ffi if $ffi;
    for my $path (_candidates()) {
        next if !-f $path;
        $ffi = FFI::Platypus->new(api => 2, lib => $path);
        return $ffi;
    }
    croak 'Math::RiceMath::Agn: the C library was not found; set RICEMATH_CAPI_LIB. Looked in: ' . join q{, }, _candidates();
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
