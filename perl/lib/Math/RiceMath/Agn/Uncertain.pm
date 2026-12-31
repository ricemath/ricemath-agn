package Math::RiceMath::Agn::Uncertain;

use strict;
use warnings;

our $VERSION = '0.1.0';

sub new {
    my ($class, %field) = @_;
    return bless {%field}, $class;
}

sub value    { return $_[0]{value} }
sub std_dev  { return $_[0]{std_dev} }
sub warning  { return $_[0]{warning} }
sub gradient { return $_[0]{gradient} }

1;

=head1 NAME

Math::RiceMath::Agn::Uncertain - ricemath-agn Perl binding

=head1 DESCRIPTION

See the distribution README for calls, settings and errors.

=cut
