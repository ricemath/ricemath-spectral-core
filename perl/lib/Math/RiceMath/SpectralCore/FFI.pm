package Math::RiceMath::SpectralCore::FFI;

use strict;
use warnings;

use File::Basename ();
use File::Spec     ();
use FFI::Platypus 2.00;
use FFI::Platypus::Buffer               ();
use FFI::Platypus::Record               ();
use Math::RiceMath::SpectralCore::Error ();

our $VERSION = '0.0.0';

my $ffi;

sub library_candidates {
    my $dir  = File::Basename::dirname( File::Spec->rel2abs(__FILE__) );
    my $root = File::Spec->catdir( $dir, ( File::Spec->updir ) x 5 );
    my $ext  = $^O eq 'darwin' ? 'dylib' : 'so';
    my $built
        = File::Spec->catfile( $root, 'target', 'release', "libricemath_spectral_core_capi.$ext" );
    my @list;
    if ( defined $ENV{RICEMATH_SPECTRAL_CORE_LIB} and length $ENV{RICEMATH_SPECTRAL_CORE_LIB} ) {
        push @list, $ENV{RICEMATH_SPECTRAL_CORE_LIB};
    }
    return ( @list, $built );
}

sub library_path {
    my @list = library_candidates();
    for my $path (@list) {
        return $path if -f $path;
    }
    Math::RiceMath::SpectralCore::Error::LibraryNotFound->throw(
        message => 'library not found: RICEMATH_SPECTRAL_CORE_LIB or ' . $list[-1] );
    return;
}

sub platypus {
    return $ffi if $ffi;
    my $path = library_path();
    my $new  = FFI::Platypus->new( api => 2, lib => $path );
    for my $name (qw(Detail C64 C32 Variance64 Variance32 Polar64 Polar32)) {
        $new->type( "record(Math::RiceMath::SpectralCore::FFI::$name)", "rec_$name" );
    }
    $ffi = $new;
    return $ffi;
}

sub function {
    my ( $class, $cname, $args, $ret ) = @_;
    return platypus()->function( $cname => $args => $ret );
}

sub pointer {
    my ( $class, $buffer ) = @_;
    return scalar( FFI::Platypus::Buffer::scalar_to_pointer( ${$buffer} ) );
}

sub new_detail {
    return Math::RiceMath::SpectralCore::FFI::Detail->new;
}

## no critic (Modules::ProhibitMultiplePackages) -- the record classes belong to the loader
package Math::RiceMath::SpectralCore::FFI::Detail;
use FFI::Platypus::Record;
record_layout_1( sint32 => 'kind', 'string(32)' => 'argument', 'string(64)' => 'reason' );

package Math::RiceMath::SpectralCore::FFI::C64;
use FFI::Platypus::Record;
record_layout_1( double => 're', double => 'im' );

package Math::RiceMath::SpectralCore::FFI::C32;
use FFI::Platypus::Record;
record_layout_1( float => 're', float => 'im' );

package Math::RiceMath::SpectralCore::FFI::Variance64;
use FFI::Platypus::Record;
record_layout_1( double => 're', double => 'im', double => 'covariance' );

package Math::RiceMath::SpectralCore::FFI::Variance32;
use FFI::Platypus::Record;
record_layout_1( float => 're', float => 'im', float => 'covariance' );

package Math::RiceMath::SpectralCore::FFI::Polar64;
use FFI::Platypus::Record;
record_layout_1(
    double => 'amplitude',
    double => 'amplitude_std_dev',
    double => 'phase',
    double => 'phase_std_dev',
);

package Math::RiceMath::SpectralCore::FFI::Polar32;
use FFI::Platypus::Record;
record_layout_1(
    float => 'amplitude',
    float => 'amplitude_std_dev',
    float => 'phase',
    float => 'phase_std_dev',
);

1;

__END__

=head1 NAME

Math::RiceMath::SpectralCore::FFI - internal loader of the C library

=head1 DESCRIPTION

Internal. Finds the C library, makes the L<FFI::Platypus> object and the
record classes of the result structs and of the detail struct.
The library is the path in C<RICEMATH_SPECTRAL_CORE_LIB>, else
C<target/release/libricemath_spectral_core_capi.so> (C<.dylib> on macOS) under
the repository root. When neither exists, it throws
C<Math::RiceMath::SpectralCore::Error::LibraryNotFound>.

=head1 FUNCTIONS

=head2 library_candidates

Gives the paths that are tried, in order.

=head2 library_path

Gives the path of the library, or throws.

=head2 platypus

Gives the shared L<FFI::Platypus> object.

=head2 function

Class method. Makes a function object from the C name, the argument types and the return type.

=head2 pointer

Class method. Gives the address of the string that a scalar reference holds.

=head2 new_detail

Gives a new detail record.

=cut
