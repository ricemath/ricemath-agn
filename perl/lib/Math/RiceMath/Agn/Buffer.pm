package Math::RiceMath::Agn::Buffer;

use strict;
use warnings;
use FFI::Platypus::Buffer qw(scalar_to_buffer buffer_to_scalar);
use FFI::Platypus::Memory qw(free memcpy);

our $VERSION = '0.1.0';

sub ptr { return $_[0]{ptr} }

sub read {    ## no critic (ProhibitBuiltinHomonyms)
    my ($self) = @_;
    return buffer_to_scalar($self->{ptr}, $self->{size});
}

sub write {    ## no critic (ProhibitBuiltinHomonyms)
    my ($self, $data) = @_;
    my ($src,  $len)  = scalar_to_buffer($data);
    memcpy($self->{ptr}, $src, $len);
    return $self;
}

sub DESTROY {
    my ($self) = @_;
    free($self->{ptr}) if $self->{ptr};
    $self->{ptr} = 0;
    return;
}

1;

=head1 NAME

Math::RiceMath::Agn::Buffer - ricemath-agn Perl binding

=head1 DESCRIPTION

See the distribution README for calls, settings and errors.

=cut
