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
    [ 'fftn',         qw(x:c shape:z axes:z direction:i norm:i out:oc scratch:scn) ],
    [   'fftn_u',
        qw(x:c std_dev:sd shape:z axes:z direction:i norm:i out:oc variance:ov scratch:scn)
    ],
    [ 'rfftn',                  qw(x:r shape:z axes:z norm:i out:orh scratch:scr1) ],
    [   'rfftn_u',
        qw(x:r std_dev:sd shape:z axes:z norm:i out:orh variance:ov scratch:scr1)
    ],
    [ 'irfftn',   qw(x:c shape:z axes:z norm:i out:orn scratch:scr2) ],
    [ 'irfftn_u', qw(x:c std_dev:sd shape:z axes:z norm:i out:orn out_std_dev:os scratch:scr2) ],
    [ 'hartley',         qw(x:r norm:i out:or) ],
    [ 'inverse_hartley', qw(x:r norm:i out:or) ],
    [ 'hartley_u',       qw(x:r std_dev:sd norm:i out:or std_out:os) ],
    [ 'mdct',            qw(x:r window:r out:omd) ],
    [ 'imdct',           qw(x:r window:r out:oimd) ],
    [ 'walsh_hadamard',         qw(x:r order:i norm:i out:or) ],
    [ 'inverse_walsh_hadamard', qw(x:r order:i norm:i out:or) ],
    [ 'fftfreq',                qw(spacing:d out:on) ],
    [ 'rfftfreq',               qw(n:n spacing:d out:of) ],
    [ 'fftshift',               qw(x:cm shape:z axes:z) ],
    [ 'ifftshift',              qw(x:cm shape:z axes:z) ],
    [ 'real_transform',         qw(x:r kind:i norm:i out:or scratch:scr) ],
    [ 'inverse_real_transform', qw(x:r kind:i norm:i out:or scratch:scr) ],
    [ 'real_transform_u',       qw(x:r std_dev:sd kind:i norm:i out:or std_out:os scratch:scr) ],
    [ 'transform_axes',         qw(x:c shape:z kinds:k norm:i out:oc scratch:sct) ],
    [   'transform_axes_u',
        qw(x:c std_dev:sd shape:z kinds:k norm:i out:oc variance:ov scratch:sct)
    ],
    [ 'fft_batch', qw(x:c offsets:z direction:i norm:i out:oc scratch:scb) ],
    [   'fft_batch_u',
        qw(x:c std_dev:sd offsets:z direction:i norm:i out:oc variance:ov scratch:scb)
    ],
);

# The size functions: name, then the argument tokens. n size_t, i int32, z size_t list, k int32 list.
my @LEN_TABLE = (
    [ 'fftn_scratch_len',           qw(shape:z axes:z) ],
    [ 'rfftn_scratch_len',          qw(shape:z axes:z) ],
    [ 'irfftn_scratch_len',         qw(shape:z axes:z) ],
    [ 'real_scratch_len',           qw(n:n kind:i) ],
    [ 'transform_axes_scratch_len', qw(shape:z kinds:k) ],
    [ 'fft_batch_scratch_len',      qw(offsets:z) ],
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
    $data = [$data]                         if defined $data && !ref $data;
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

# A list argument: pack it, keep it, give (pointer, length); the pair is kept for the size call.
sub _list_arg {
    my ( $code, $s, $name, $value ) = @_;
    croak "$name: array reference expected" if ref $value ne 'ARRAY';
    my $buf = pack $code, @{$value};
    push @{ $s->{keep} }, \$buf;
    my @pair = ( Math::RiceMath::SpectralCore::FFI->pointer( \$buf ), scalar @{$value} );
    $s->{named}{$name} = \@pair;
    $s->{list}{$name}  = $value;
    return @pair;
}

# The scratch buffer of a function with a size function that takes list arguments.
sub _scratch_for {
    my ( $s, $name, $fname, @lists ) = @_;
    my @types = map { ( 'opaque', 'size_t' ) } @lists;
    my $f     = Math::RiceMath::SpectralCore::FFI->function( "rm_spectralcore_$fname", \@types,
        'size_t' );
    return _out_array( $s, 2, $f->call( map { @{ $s->{named}{$_} } } @lists ), $name, 0 );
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
    i  => sub { $_[0]{named}{ $_[1] } = $_[2]; return $_[2] },
    n  => sub { $_[0]{named}{ $_[1] } = $_[2]; return $_[2] },
    d  => sub { return $_[2] },
    z  => sub { return _list_arg( 'J*', @_ ) },
    k  => sub { return _list_arg( 'l*', @_ ) },
    cm => sub {
        my ( $s, $name, $value ) = @_;
        my ( $p, $len,  $count ) = _in_array( $s, 2, $value, $name );
        push @{ $s->{outs} }, [ 2, $s->{keep}[-1] ];
        $s->{nx} //= $count;
        return ( $p, $len );
    },
    or => sub {
        my ( $s, $name ) = @_;
        $s->{nfft} = $s->{outlen} = $s->{nx};
        return _out_array( $s, 1, $s->{outlen}, $name, 1 );
    },
    of => sub {
        my ( $s, $name ) = @_;
        $s->{outlen} = int( $s->{named}{n} / 2 ) + 1;
        return _out_array( $s, 1, $s->{outlen}, $name, 1 );
    },
    scn => sub { return _scratch_for( @_[ 0, 1 ], 'fftn_scratch_len',           qw(shape axes) ) },
    sct => sub { return _scratch_for( @_[ 0, 1 ], 'transform_axes_scratch_len', qw(shape kinds) ) },
    scb => sub { return _scratch_for( @_[ 0, 1 ], 'fft_batch_scratch_len',      qw(offsets) ) },
    scr => sub {
        my ( $s, $name ) = @_;
        my $f = Math::RiceMath::SpectralCore::FFI->function( 'rm_spectralcore_real_scratch_len',
            [ 'size_t', 'sint32' ], 'size_t' );
        return _out_array( $s, 2, $f->call( $s->{nx}, $s->{named}{kind} ), $name, 0 );
    },
    scr1 => sub { return _scratch_for( @_[ 0, 1 ], 'rfftn_scratch_len',  qw(shape axes) ) },
    scr2 => sub { return _scratch_for( @_[ 0, 1 ], 'irfftn_scratch_len', qw(shape axes) ) },
    orh  => sub {
        my ( $s, $name ) = @_;
        my @shape = @{ $s->{list}{shape} };
        my $axis  = $s->{list}{axes}[-1] // 0;
        my $total = 1;
        $total *= $_ for @shape;
        my $n = $shape[$axis] // 1;
        $s->{outlen} = $total / $n * ( int( $n / 2 ) + 1 );
        return _out_array( $s, 2, $s->{outlen}, $name, 1 );
    },
    orn => sub {
        my ( $s, $name ) = @_;
        my $total = 1;
        $total *= $_ for @{ $s->{list}{shape} };
        $s->{outlen} = $total;
        return _out_array( $s, 1, $total, $name, 1 );
    },
    omd => sub {
        my ( $s, $name ) = @_;
        $s->{outlen} = int( $s->{nx} / 2 );
        return _out_array( $s, 1, $s->{outlen}, $name, 1 );
    },
    oimd => sub {
        my ( $s, $name ) = @_;
        $s->{outlen} = 2 * $s->{nx};
        return _out_array( $s, 1, $s->{outlen}, $name, 1 );
    },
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

my %CTYPES = ( i => ['sint32'], n => ['size_t'] );

sub _ctypes {
    my ( $type, $bits ) = @_;
    return ( $bits == 32 ? 'float' : 'double' ) if $type eq 'd';
    return @{ $CTYPES{$type} // [ 'opaque', 'size_t' ] };
}

sub _make_array {
    my ( $cname, $tokens, $bits ) = @_;
    my @tok   = map { [ split /:/xms ] } @{$tokens};
    my @types = ( ( map { _ctypes( $_->[1], $bits ) } @tok ), 'rec_Detail*' );
    my $func;
    return sub {
        my @arg = @_;
        $func //= Math::RiceMath::SpectralCore::FFI->function( $cname, \@types, 'sint32' );
        my $state = { bits => $bits, keep => [], outs => [], named => {} };
        my @call;
        for my $t (@tok) {
            my $takes = $t->[1] =~ /\A(?:c|r|sd|i|n|d|z|k|cm|on)\z/xms;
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

sub _make_len {
    my ( $cname, $tokens ) = @_;
    my @tok   = map { [ split /:/xms ] } @{$tokens};
    my @types = map { _ctypes( $_->[1], 64 ) } @tok;
    my $func;
    return sub {
        my @arg = @_;
        $func //= Math::RiceMath::SpectralCore::FFI->function( $cname, \@types, 'size_t' );
        my $state = { bits => 64, keep => [], outs => [], named => {} };
        my @call  = map { $HANDLER{ $_->[1] }->( $state, $_->[0], shift @arg ) } @tok;
        return $func->call(@call);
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

for my $row (@LEN_TABLE) {
    my ( $name, @tokens ) = @{$row};
    _install( $name,         _make_len( "rm_spectralcore_$name", \@tokens ) );
    _install( "${name}_f32", _make_len( "rm_spectralcore_$name", \@tokens ) );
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

=head2 fftn

C<fftn($x, $shape, $axes, $direction, $norm)> gives the complex array.

=head2 fftn_f32

The C<float> twin of L</fftn>.

=head2 fftn_u

C<fftn_u($x, $std_dev, $shape, $axes, $direction, $norm)> gives the list C<($out, $variance)>.

=head2 fftn_u_f32

The C<float> twin of L</fftn_u>.

=head2 fftfreq

C<fftfreq($spacing, $n)> gives C<$n> frequencies.

=head2 fftfreq_f32

The C<float> twin of L</fftfreq>.

=head2 rfftfreq

C<rfftfreq($n, $spacing)> gives C<$n / 2 + 1> frequencies.

=head2 rfftfreq_f32

The C<float> twin of L</rfftfreq>.

=head2 fftshift

C<fftshift($x, $shape, $axes)> gives a shifted copy of the complex array.

=head2 fftshift_f32

The C<float> twin of L</fftshift>.

=head2 ifftshift

C<ifftshift($x, $shape, $axes)> gives a copy of the complex array with the shift undone.

=head2 ifftshift_f32

The C<float> twin of L</ifftshift>.

=head2 real_transform

C<real_transform($x, $kind, $norm)> gives the real array.

=head2 real_transform_f32

The C<float> twin of L</real_transform>.

=head2 inverse_real_transform

C<inverse_real_transform($x, $kind, $norm)> gives the real array.

=head2 inverse_real_transform_f32

The C<float> twin of L</inverse_real_transform>.

=head2 real_transform_u

C<real_transform_u($x, $std_dev, $kind, $norm)> gives the list C<($out, $std_out)>.

=head2 real_transform_u_f32

The C<float> twin of L</real_transform_u>.

=head2 transform_axes

C<transform_axes($x, $shape, $kinds, $norm)> gives the complex array.

=head2 transform_axes_f32

The C<float> twin of L</transform_axes>.

=head2 transform_axes_u

C<transform_axes_u($x, $std_dev, $shape, $kinds, $norm)> gives the list C<($out, $variance)>.

=head2 transform_axes_u_f32

The C<float> twin of L</transform_axes_u>.

=head2 fft_batch

C<fft_batch($x, $offsets, $direction, $norm)> gives the complex array.

=head2 fft_batch_f32

The C<float> twin of L</fft_batch>.

=head2 fft_batch_u

C<fft_batch_u($x, $std_dev, $offsets, $direction, $norm)> gives the list C<($out, $variance)>.

=head2 fft_batch_u_f32

The C<float> twin of L</fft_batch_u>.

=head2 fftn_scratch_len

C<fftn_scratch_len($shape, $axes)> gives the number of complex scratch values.

=head2 fftn_scratch_len_f32

The C<float> twin of L</fftn_scratch_len>.

=head2 real_scratch_len

C<real_scratch_len($n, $kind)> gives the number of complex scratch values.

=head2 real_scratch_len_f32

The C<float> twin of L</real_scratch_len>.

=head2 transform_axes_scratch_len

C<transform_axes_scratch_len($shape, $kinds)> gives the number of complex scratch values.

=head2 transform_axes_scratch_len_f32

The C<float> twin of L</transform_axes_scratch_len>.

=head2 fft_batch_scratch_len

C<fft_batch_scratch_len($offsets)> gives the number of complex scratch values.

=head2 fft_batch_scratch_len_f32

The C<float> twin of L</fft_batch_scratch_len>.

A C<$shape> and C<$axes> are array references of sizes. C<$kinds> is an array reference of
transform kinds. C<$offsets> is an array reference with the row bounds of a batch.


=head2 rfftn

C<rfftn($x, $shape, $axes, $norm)>: Transform a real array along chosen axes. The last axis in axes keeps n/2+1 values.

=head2 rfftn_f32

The C<float> twin of L</rfftn>.

=head2 rfftn_u

C<rfftn_u($x, $std_dev, $shape, $axes, $norm)>: The same as rfftn, with the variance of each output.

=head2 rfftn_u_f32

The C<float> twin of L</rfftn_u>.

=head2 irfftn

C<irfftn($x, $shape, $axes, $norm)>: Undo rfftn. shape is the shape of the real result.

=head2 irfftn_f32

The C<float> twin of L</irfftn>.

=head2 irfftn_u

C<irfftn_u($x, $std_dev, $shape, $axes, $norm)>: The same as irfftn, with the standard uncertainty of each output.

=head2 irfftn_u_f32

The C<float> twin of L</irfftn_u>.

=head2 hartley

C<hartley($x, $norm)>: Hartley transform of a real array: the sum of x[j] times cas(2 pi j k / n), where cas is cos plus sin.

=head2 hartley_f32

The C<float> twin of L</hartley>.

=head2 inverse_hartley

C<inverse_hartley($x, $norm)>: Undo hartley for the same norm.

=head2 inverse_hartley_f32

The C<float> twin of L</inverse_hartley>.

=head2 hartley_u

C<hartley_u($x, $std_dev, $norm)>: The same as hartley, with the standard uncertainty of each output.

=head2 hartley_u_f32

The C<float> twin of L</hartley_u>.

=head2 mdct

C<mdct($x, $window)>: Modified cosine transform of 2N samples to N values.

=head2 mdct_f32

The C<float> twin of L</mdct>.

=head2 imdct

C<imdct($x, $window)>: Inverse of mdct: N values to 2N windowed samples. Blocks that overlap by N add to the signal for a Princen-Bradley window.

=head2 imdct_f32

The C<float> twin of L</imdct>.

=head2 walsh_hadamard

C<walsh_hadamard($x, $order, $norm)>: Walsh-Hadamard transform of a real array. The length is a power of 2.

=head2 walsh_hadamard_f32

The C<float> twin of L</walsh_hadamard>.

=head2 inverse_walsh_hadamard

C<inverse_walsh_hadamard($x, $order, $norm)>: Undo walsh_hadamard for the same order and norm.

=head2 inverse_walsh_hadamard_f32

The C<float> twin of L</inverse_walsh_hadamard>.

=head2 rfftn_scratch_len

C<rfftn_scratch_len($shape, $axes)>: Give the scratch length that rfftn needs. Perl makes the scratch itself.

=head2 rfftn_scratch_len_f32

The C<float> twin of L</rfftn_scratch_len>.

=head2 irfftn_scratch_len

C<irfftn_scratch_len($shape, $axes)>: Give the scratch length that irfftn needs. Perl makes the scratch itself.

=head2 irfftn_scratch_len_f32

The C<float> twin of L</irfftn_scratch_len>.
=head1 ERRORS

A non-zero C status throws an object of a subclass of
L<Math::RiceMath::SpectralCore::Error>: C<InvalidInput>, C<Length>, C<Overflow>,
C<NullPointer> or C<Internal>. The fields C<status>, C<kind>, C<kind_name>, C<field>
and C<reason> come from the C detail. A missing library throws C<LibraryNotFound>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
