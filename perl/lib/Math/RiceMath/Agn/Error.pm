package Math::RiceMath::Agn::Error;

use strict;
use warnings;
use overload '""' => \&to_string, 'bool' => sub { 1 }, fallback => 1;

our $VERSION = '0.1.0';

sub new {
    my ($class, %field) = @_;
    return bless {%field}, $class;
}

sub kind     { return $_[0]{kind} }
sub argument { return $_[0]{argument} }
sub reason   { return $_[0]{reason} }
sub status   { return $_[0]{status} }
sub line     { return $_[0]{line} }
sub start    { return $_[0]{start} }
sub end      { return $_[0]{end} }

sub to_string {
    my ($self) = @_;
    my $text = 'ricemath-agn error ' . $self->{kind};
    $text .= " (argument $self->{argument})" if length $self->{argument};
    $text .= ": $self->{reason}"             if length $self->{reason};
    return "$text\n";
}

1;

=head1 NAME

Math::RiceMath::Agn::Error - ricemath-agn Perl binding

=head1 DESCRIPTION

See the distribution README for calls, settings and errors.

=cut
