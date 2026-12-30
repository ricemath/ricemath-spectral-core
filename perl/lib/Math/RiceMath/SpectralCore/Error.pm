package Math::RiceMath::SpectralCore::Error;

use strict;
use warnings;

use overload
    q{""}    => 'message',
    'bool'   => sub {1},
    fallback => 1;

our $VERSION = '0.1.0';

my @FIELDS    = qw(status kind kind_name field reason position message);
my %KIND_NAME = (
    1 => 'invalid_input',
    2 => 'length',
    3 => 'overflow',
    4 => 'null_pointer',
    5 => 'internal',
);

sub new {
    my ( $class, %arg ) = @_;
    my $self = bless {%arg}, $class;
    $self->{kind_name} //= $KIND_NAME{ $self->{kind} // q{} };
    $self->{message}   //= $self->_default_message;
    return $self;
}

sub throw {
    my ( $class, %arg ) = @_;
    die $class->new(%arg);    ## no critic (ErrorHandling::RequireCarping) -- the object is the exception
}

sub _default_message {
    my ($self) = @_;
    my @part = grep { defined and length } @{$self}{qw(kind_name field reason)};
    return join q{: }, @part;
}

for my $field (@FIELDS) {
    my $code = sub { return $_[0]->{$field} };
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- accessors are made from one list
    no strict 'refs';
    *{ __PACKAGE__ . q{::} . $field } = $code;
}

## no critic (Modules::ProhibitMultiplePackages) -- the error classes are small and share this file
package Math::RiceMath::SpectralCore::Error::InvalidInput;
use parent -norequire, 'Math::RiceMath::SpectralCore::Error';

package Math::RiceMath::SpectralCore::Error::Length;
use parent -norequire, 'Math::RiceMath::SpectralCore::Error';

package Math::RiceMath::SpectralCore::Error::Overflow;
use parent -norequire, 'Math::RiceMath::SpectralCore::Error';

package Math::RiceMath::SpectralCore::Error::NullPointer;
use parent -norequire, 'Math::RiceMath::SpectralCore::Error';

package Math::RiceMath::SpectralCore::Error::Internal;
use parent -norequire, 'Math::RiceMath::SpectralCore::Error';

package Math::RiceMath::SpectralCore::Error::LibraryNotFound;
use parent -norequire, 'Math::RiceMath::SpectralCore::Error';

1;

__END__

=head1 NAME

Math::RiceMath::SpectralCore::Error - error classes of the spectral core binding

=head1 SYNOPSIS

    use Math::RiceMath::SpectralCore qw(fft);
    my $ok = eval { fft( undef, 0, 0 ); 1 };
    if ( !$ok and ref $@ and $@->isa('Math::RiceMath::SpectralCore::Error') ) {
        print $@->kind_name, q{ }, $@->field, "\n";
    }

=head1 DESCRIPTION

A function of the binding throws an object of one of these classes when the C
function returns a non-zero status. The classes are
C<::InvalidInput> (status 1), C<::Length> (2), C<::Overflow> (3),
C<::NullPointer> (4), C<::Internal> (5) and C<::LibraryNotFound>.
All are subclasses of C<Math::RiceMath::SpectralCore::Error>.
The object gives the text as a string.

=head1 METHODS

=head2 throw

Class method. Makes an object from the named arguments and dies with it.

=head2 new

Class method. Makes an object from the named arguments.

=head2 status

The C status code, or undef.

=head2 kind

The kind of the C detail.

=head2 kind_name

The name of the kind, such as C<invalid_input>.

=head2 field

The name of the argument that the C detail gives.

=head2 reason

The short text of the C detail.

=head2 position

Undef: the C detail has no position.

=head2 message

The text of the error. The object gives it when used as a string.

=cut

