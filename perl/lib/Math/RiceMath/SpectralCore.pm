package Math::RiceMath::SpectralCore;

use strict;
use warnings;

use Carp qw(croak);
use Exporter 'import';
use Math::RiceMath::SpectralCore::Error ();
use Math::RiceMath::SpectralCore::FFI   ();

our $VERSION   = '0.0.0';
our @EXPORT_OK = ();

my %ERROR_CLASS = (
    1 => 'InvalidInput',
    2 => 'Length',
    3 => 'Overflow',
    4 => 'NullPointer',
    5 => 'Internal',
);

# The table of the array functions: name, then the C arguments in order.
# A token is name:type. Types: c complex in, r real in, sd std_dev (complex when x is),
# i int32, oc/oh complex out (n, n/2+1), on real out of the length of the argument, ov variance
# out, os real std_dev out, sc scratch. Inputs of a Perl call are the c, r, sd, i and on tokens.
my @ARRAY_TABLE = (
    [ 'dft_direct',   qw(x:c direction:i norm:i out:oc) ],
    [ 'dft_direct_u', qw(x:c std_dev:sd direction:i norm:i out:oc variance:ov) ],
    [ 'fft',          qw(x:c direction:i norm:i out:oc scratch:sc) ],
    [ 'fft_u',        qw(x:c std_dev:sd direction:i norm:i out:oc variance:ov scratch:sc) ],
    [ 'rfft',         qw(x:r norm:i out:oh scratch:sc) ],
    [ 'rfft_u',       qw(x:r std_dev:sd norm:i out:oh variance:ov scratch:sc) ],
    [ 'irfft',        qw(x:c norm:i out:on scratch:sc) ],
    [ 'irfft_u',      qw(x:c std_dev:sd norm:i out:on out_std_dev:os scratch:sc) ],
);

my %BITS = ( 64 => { pack => 'd', size => 8 }, 32 => { pack => 'f', size => 4 } );

sub _throw {
    my ( $status, $detail ) = @_;
    my $class = 'Math::RiceMath::SpectralCore::Error::' . ( $ERROR_CLASS{$status} // 'Internal' );
    my %text  = map { $_ => scalar $detail->$_ } qw(argument reason);
    s/\0.*//xms for values %text;
    return $class->throw(
        status => $status,
        kind   => $detail->kind,
        field  => $text{argument},
        reason => $text{reason},
    );
}

sub _pack_in {
    my ( $bits, $width, $data, $name ) = @_;
    my @flat;
    $data = [$data]                         if defined $data and !ref $data;
    croak "$name: array reference expected" if ref $data ne 'ARRAY';
    for my $item ( @{$data} ) {
        if ( $width == 1 ) { push @flat, $item; next }
        croak "$name: [re, im] expected" if ref $item ne 'ARRAY' or @{$item} != $width;
        push @flat, @{$item};
    }
    return ( pack( $BITS{$bits}{pack} . q{*}, @flat ), scalar @flat / $width );
}

sub _unpack_out {
    my ( $bits, $width, $buffer ) = @_;
    my @flat = unpack $BITS{$bits}{pack} . q{*}, $buffer;
    return \@flat if $width == 1;
    my @out;
    push @out, [ splice @flat, 0, $width ] while @flat;
    return \@out;
}

sub _scratch_len {
    my ($n) = @_;
    my $f = Math::RiceMath::SpectralCore::FFI->function( 'rm_spectralcore_fft_scratch_len',
        ['size_t'], 'size_t' );
    return $f->call($n);
}

# Each handler: ( state, bits, token name, value ) gives the C arguments and notes the outputs.
sub _in_array {
    my ( $s, $width, $value, $name ) = @_;
    my ( $buf, $len ) = _pack_in( $s->{bits}, $width, $value, $name );
    push @{ $s->{keep} }, \$buf;
    return ( Math::RiceMath::SpectralCore::FFI->pointer( \$buf ), $len, $len );
}

sub _out_array {
    my ( $s, $width, $len, $name, $keep_out ) = @_;
    my $buf = "\0" x ( $BITS{ $s->{bits} }{size} * $width * $len );
    push @{ $s->{keep} }, \$buf;
    push @{ $s->{outs} }, [ $width, \$buf ] if $keep_out;
    return ( Math::RiceMath::SpectralCore::FFI->pointer( \$buf ), $len );
}

my %HANDLER = (
    c => sub {
        my ( $s, $name, $value ) = @_;
        my ( $p, $len,  $count ) = _in_array( $s, 2, $value, $name );
        $s->{nx} //= $count;
        $s->{cplx} = 1;
        return ( $p, $len );
    },
    r => sub {
        my ( $s, $name, $value ) = @_;
        my ( $p, $len,  $count ) = _in_array( $s, 1, $value, $name );
        $s->{nx} //= $count;
        return ( $p, $len );
    },
    sd => sub {
        my ( $s, $name, $value ) = @_;
        my ( $p, $len ) = _in_array( $s, $s->{cplx} ? 2 : 1, $value, $name );
        return ( $p, $len );
    },
    i  => sub { return $_[2] },
    oc => sub {
        my ( $s, $name ) = @_;
        $s->{nfft} = $s->{outlen} = $s->{nx};
        return _out_array( $s, 2, $s->{outlen}, $name, 1 );
    },
    oh => sub {
        my ( $s, $name ) = @_;
        $s->{nfft}   = $s->{nx};
        $s->{outlen} = int( $s->{nx} / 2 ) + 1;
        return _out_array( $s, 2, $s->{outlen}, $name, 1 );
    },
    on => sub {
        my ( $s, $name, $value ) = @_;
        $s->{nfft} = $s->{outlen} = $value;
        return _out_array( $s, 1, $value, $name, 1 );
    },
    ov => sub { return _out_array( $_[0], 3, $_[0]{outlen}, $_[1], 1 ) },
    os => sub { return _out_array( $_[0], 1, $_[0]{outlen}, $_[1], 1 ) },
    sc => sub {
        my ( $s, $name ) = @_;
        return _out_array( $s, 2, _scratch_len( $s->{nfft} ), $name, 0 );
    },
);

my %CTYPES = ( i => ['sint32'], );

sub _ctypes {
    my ($type) = @_;
    return @{ $CTYPES{$type} // [ 'opaque', 'size_t' ] };
}

sub _make_array {
    my ( $cname, $tokens, $bits ) = @_;
    my @tok   = map { [ split /:/xms ] } @{$tokens};
    my @types = ( ( map { _ctypes( $_->[1] ) } @tok ), 'rec_Detail*' );
    my $func;
    return sub {
        my @arg = @_;
        $func //= Math::RiceMath::SpectralCore::FFI->function( $cname, \@types, 'sint32' );
        my $state = { bits => $bits, keep => [], outs => [] };
        my @call;
        for my $t (@tok) {
            my $takes = $t->[1] =~ /\A(?:c|r|sd|i|on)\z/xms;
            push @call, $HANDLER{ $t->[1] }->( $state, $t->[0], $takes ? shift @arg : undef );
        }
        my $detail = Math::RiceMath::SpectralCore::FFI->new_detail;
        my $status = $func->call( @call, $detail );
        _throw( $status, $detail ) if $status;
        my @result = map { _unpack_out( $bits, $_->[0], ${ $_->[1] } ) } @{ $state->{outs} };
        return wantarray ? @result : $result[0];
    };
}

sub _make_polar {
    my ( $cname, $bits ) = @_;
    my $func;
    my $class = "Math::RiceMath::SpectralCore::FFI::%s$bits";
    return sub {
        my ( $value, $variance ) = @_;
        $func //= Math::RiceMath::SpectralCore::FFI->function( $cname,
            [ "rec_C$bits", "rec_Variance$bits", "rec_Polar$bits*", 'rec_Detail*' ], 'sint32' );
        croak 'value: [re, im] expected' if ref $value ne 'ARRAY' or @{$value} != 2;
        croak 'variance: [re, im, covariance] expected'
            if ref $variance ne 'ARRAY'
            or @{$variance} != 3;
        my $c = sprintf( $class, 'C' )->new( re => $value->[0], im => $value->[1] );
        my $v = sprintf( $class, 'Variance' )->new(
            re         => $variance->[0],
            im         => $variance->[1],
            covariance => $variance->[2],
        );
        my $out    = sprintf( $class, 'Polar' )->new;
        my $detail = Math::RiceMath::SpectralCore::FFI->new_detail;
        my $status = $func->call( $c, $v, $out, $detail );
        _throw( $status, $detail ) if $status;
        return { map { $_ => $out->$_ } qw(amplitude amplitude_std_dev phase phase_std_dev) };
    };
}

sub _make_scratch_len {
    my ($cname) = @_;
    return sub {
        my ($n) = @_;
        my $f = Math::RiceMath::SpectralCore::FFI->function( $cname, ['size_t'], 'size_t' );
        return $f->call($n);
    };
}

sub _make_next_fast_len {
    my ($cname) = @_;
    return sub {
        my ($n) = @_;
        my $f = Math::RiceMath::SpectralCore::FFI->function( $cname,
            [ 'size_t', 'size_t*', 'rec_Detail*' ], 'sint32' );
        my $out    = 0;
        my $detail = Math::RiceMath::SpectralCore::FFI->new_detail;
        my $status = $f->call( $n, \$out, $detail );
        _throw( $status, $detail ) if $status;
        return $out;
    };
}

# One list of ( public name, maker ); the _f32 twin of each name is made in the same loop.
my @PUBLIC = (
    [ 'polar',           sub { _make_polar(@_) },              'polar' ],
    [ 'fft_scratch_len', sub { _make_scratch_len( $_[0] ) },   'fft_scratch_len' ],
    [ 'next_fast_len',   sub { _make_next_fast_len( $_[0] ) }, 'next_fast_len' ],
);

sub _install {
    my ( $name, $code ) = @_;
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- the subs are made from one table
    no strict 'refs';
    *{ __PACKAGE__ . q{::} . $name } = $code;
    push @EXPORT_OK, $name;
    return;
}

for my $row (@ARRAY_TABLE) {
    my ( $name, @tokens ) = @{$row};
    _install( $name,         _make_array( "rm_spectralcore_$name",       \@tokens, 64 ) );
    _install( "${name}_f32", _make_array( "rm_spectralcore_${name}_f32", \@tokens, 32 ) );
}

for my $row (@PUBLIC) {
    my ( $name, $maker, $base ) = @{$row};
    if ( $name eq 'polar' ) {
        _install( $name,         _make_polar( "rm_spectralcore_$base",       64 ) );
        _install( "${name}_f32", _make_polar( "rm_spectralcore_${base}_f32", 32 ) );
    }
    else {
        # The C library has one export for both float types.
        _install( $name,         $maker->("rm_spectralcore_$base") );
        _install( "${name}_f32", $maker->("rm_spectralcore_$base") );
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::SpectralCore - Perl binding of the RiceMath spectral core C library

=head1 SYNOPSIS

    use Math::RiceMath::SpectralCore qw(fft polar);

    my $y = fft( [ [ 1, 0 ], [ 2, 0 ], [ 3, 0 ], [ 4, 0 ] ], 0, 0 );

=head1 DESCRIPTION

This module binds the C library of the spectral core with L<FFI::Platypus>.
Each function has an C<_f32> twin for C<float>. A complex number is C<[re, im]>.
A variance is C<[re, im, covariance]>. A function takes only the inputs and gives the
outputs: the C<out>, C<variance>, C<out_std_dev> and C<scratch> buffers are made inside.
C<direction> is 0 (forward) or 1 (inverse). C<norm> is 0 (backward), 1 (ortho) or 2 (forward).
A C<std_dev> is an array reference with one value per sample, or one value for all samples
(a single item, or a plain number for real samples).

=head1 FUNCTIONS

=head2 polar

C<polar($value, $variance)> gives a hash reference with C<amplitude>,
C<amplitude_std_dev>, C<phase> and C<phase_std_dev>.

=head2 polar_f32

The C<float> twin of L</polar>.

=head2 dft_direct

C<dft_direct($x, $direction, $norm)> gives the complex array.

=head2 dft_direct_f32

The C<float> twin of L</dft_direct>.

=head2 dft_direct_u

C<dft_direct_u($x, $std_dev, $direction, $norm)> gives the list C<($out, $variance)>.

=head2 dft_direct_u_f32

The C<float> twin of L</dft_direct_u>.

=head2 fft

C<fft($x, $direction, $norm)> gives the complex array.

=head2 fft_f32

The C<float> twin of L</fft>.

=head2 fft_u

C<fft_u($x, $std_dev, $direction, $norm)> gives the list C<($out, $variance)>.

=head2 fft_u_f32

The C<float> twin of L</fft_u>.

=head2 rfft

C<rfft($x, $norm)> takes real samples and gives C<n / 2 + 1> complex values.

=head2 rfft_f32

The C<float> twin of L</rfft>.

=head2 rfft_u

C<rfft_u($x, $std_dev, $norm)> gives the list C<($out, $variance)>.

=head2 rfft_u_f32

The C<float> twin of L</rfft_u>.

=head2 irfft

C<irfft($x, $norm, $n)> takes C<n / 2 + 1> complex values and gives C<$n> real values.

=head2 irfft_f32

The C<float> twin of L</irfft>.

=head2 irfft_u

C<irfft_u($x, $std_dev, $norm, $n)> gives the list C<($out, $out_std_dev)>.

=head2 irfft_u_f32

The C<float> twin of L</irfft_u>.

=head2 fft_scratch_len

C<fft_scratch_len($n)> gives the number of complex scratch values for a length.

=head2 fft_scratch_len_f32

The same function, for the C<float> API. The C library has one export for both.

=head2 next_fast_len

C<next_fast_len($n)> gives the next product of 2, 3 and 5 that is at least C<$n>.

=head2 next_fast_len_f32

The same function, for the C<float> API. The C library has one export for both.

=head1 ERRORS

A non-zero C status throws an object of a subclass of
L<Math::RiceMath::SpectralCore::Error>: C<InvalidInput>, C<Length>, C<Overflow>,
C<NullPointer> or C<Internal>. The fields C<status>, C<kind>, C<kind_name>, C<field>
and C<reason> come from the C detail. A missing library throws C<LibraryNotFound>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
