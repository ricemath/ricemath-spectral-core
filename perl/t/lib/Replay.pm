package Replay;

use strict;
use warnings;

use Carp                         qw(croak);
use Math::RiceMath::SpectralCore qw(
    fft fft_u rfft real_transform fftn transform_axes fftfreq rfftfreq next_fast_len polar
    fft_f32 fft_u_f32 rfft_f32 real_transform_f32 fftn_f32 transform_axes_f32
    fftfreq_f32 rfftfreq_f32 next_fast_len_f32 polar_f32
);

our $VERSION = '0.0.0';

my $ENV_NAME = 'RICEMATH_SPECTRAL_CORE_RESULTS';

# The path of the results file; dies with the name of the variable when it is not set.
sub results_path {
    my $path = $ENV{$ENV_NAME};
    croak "$ENV_NAME is not set: run the prove step of tools/gate.sh or set it to the results file"
        if !defined $path || !length $path;
    return $path;
}

# Bit helpers: 16 hexadecimal digits are a double, 8 are a float.
sub bits_to_num {
    my ($hex) = @_;
    return unpack 'f<', pack 'L<', hex $hex if length $hex == 8;
    return unpack 'd<', pack 'Q<', hex $hex;
}

sub num_to_bits {
    my ( $value, $width ) = @_;
    return sprintf '%08x',  unpack 'L<', pack 'f<', $value if $width == 32;
    return sprintf '%016x', unpack 'Q<', pack 'd<', $value;
}

# Reads the file: returns { rows => [ {...} ], end => N }.
sub read_results {
    my ($path) = @_;
    open my $fh, '<', $path or croak "cannot open $path: $!";
    my @lines = <$fh>;
    close $fh or croak "cannot close $path: $!";
    my ( @rows, $end );
    for my $line (@lines) {
        chomp $line;
        my @f = split /\t/xms, $line, -1;
        if ( $f[0] eq 'R' ) {
            croak "bad R line: $line" if @f != 8;
            my %row;
            @row{qw(tag type number case args results status detail)} = @f;
            ( $row{name} ) = split /:/xms, $row{case};
            push @rows, \%row;
        }
        elsif ( $f[0] eq 'END' ) { $end = $f[1] }
        else                     { croak "unknown line: $line" }
    }
    return { rows => \@rows, end => $end };
}

# The items of a field.
sub _items {
    my ($field) = @_;
    return [ $field eq q{-} ? () : split /,/xms, $field ];
}

sub _int {
    my ($c) = @_;
    my $t = shift @{$c};
    return substr $t, 1;
}

sub _text {
    my ($c) = @_;
    my $t = shift @{$c};
    return pack 'H*', substr $t, 1;
}

sub _num {
    my ($c) = @_;
    return bits_to_num( shift @{$c} );
}

sub _slice {
    my ( $c, $per, $kind ) = @_;
    my $count = substr shift @{$c}, 1;
    my @out;
    for ( 1 .. $count ) {
        push @out, $per == 1 ? $kind->($c) : [ map { _num($c) } 1 .. $per ];
    }
    return \@out;
}

sub _floats {
    my ($c) = @_;
    return _slice( $c, 1, \&_num );
}

sub _complex {
    my ($c) = @_;
    return _slice( $c, 2, \&_num );
}

sub _sizes {
    my ($c) = @_;
    return _slice( $c, 1, \&_int );
}

sub _texts {
    my ($c) = @_;
    return _slice( $c, 1, \&_text );
}

my %NORM = ( backward => 0, ortho => 1, forward => 2 );
my %KIND
    = ( dct1 => 0, dct2 => 1, dct3 => 2, dct4 => 3, dst1 => 4, dst2 => 5, dst3 => 6, dst4 => 7 );
my %AXIS = ( none => 0, fft => 1 );

sub _way {
    my ($name) = @_;
    return $name eq 'forward' ? 0 : 1;
}

sub _flat {
    my ($list) = @_;
    return map { @{$_} } @{$list};
}

# Each entry: the public sub, the positions of its integer arguments (direction, norm, kind,
# size), and the code that reads the fixture items, calls the sub and gives a flat list.
my %TABLE = (
    dft => {
        sub  => 'fft',
        ints => [ 1, 2 ],
        run  => sub {
            my ( $f,   $c )    = @_;
            my ( $way, $norm ) = ( _text($c), _text($c) );
            return _flat( $f->( _complex($c), _way($way), $NORM{$norm} ) );
        },
    },
    dft_u => {
        sub  => 'fft_u',
        ints => [ 2, 3 ],
        run  => sub {
            my ( $f, $c ) = @_;
            my $way = _text($c);
            my $sd  = _complex($c);
            my $n   = scalar @{$sd};
            my $x   = [ map { [ 1, 0 ] } 1 .. $n ];
            my ( undef, $var ) = $f->( $x, $sd, _way($way), 0 );
            my $back = $way eq 'forward' ? 1.0 : $n * $n * 1.0;
            return map { $_ * $back } _flat($var);
        },
    },
    rfft => {
        sub  => 'rfft',
        ints => [1],
        run  => sub { my ( $f, $c ) = @_; return _flat( $f->( _floats($c), 0 ) ) },
    },
    real_transform => {
        sub  => 'real_transform',
        ints => [ 1, 2 ],
        run  => sub {
            my ( $f, $c ) = @_;
            my $kind = _text($c);
            return @{ $f->( _floats($c), $KIND{$kind}, 0 ) };
        },
    },
    fftn => {
        sub  => 'fftn',
        ints => [ 3, 4 ],
        run  => sub {
            my ( $f,     $c )    = @_;
            my ( $shape, $axes ) = ( _sizes($c), _sizes($c) );
            return _flat( $f->( _complex($c), $shape, $axes, 0, 0 ) );
        },
    },
    mixed => {
        sub  => 'transform_axes',
        ints => [ 2, 3 ],
        run  => sub {
            my ( $f, $c ) = @_;
            my $shape = _sizes($c);
            my @kinds = map { $AXIS{$_} // 3 + $KIND{$_} } @{ _texts($c) };
            return _flat( $f->( _complex($c), $shape, \@kinds, 0 ) );
        },
    },
    fftfreq => {
        sub  => 'fftfreq',
        ints => [1],
        run  => sub { my ( $f, $c ) = @_; my $n = _int($c); return @{ $f->( _num($c), $n ) } },
    },
    rfftfreq => {
        sub  => 'rfftfreq',
        ints => [0],
        run  => sub { my ( $f, $c ) = @_; my $n = _int($c); return @{ $f->( $n, _num($c) ) } },
    },
    next_fast_len => {
        sub     => 'next_fast_len',
        ints    => [0],
        integer => 1,
        run     => sub { my ( $f, $c ) = @_; return $f->( _int($c) ) },
    },
    polar => {
        sub  => 'polar',
        ints => [],
        run  => sub {
            my ( $f, $c ) = @_;
            my @v = map { _num($c) } 1 .. 5;
            my $p = $f->( [ @v[ 0, 1 ] ], [ @v[ 2, 3, 4 ] ] );
            return map { $p->{$_} } qw(amplitude amplitude_std_dev phase phase_std_dev);
        },
    },
);

sub functions {
    my @names = sort keys %TABLE;
    return @names;
}

# Replays one row: gives { status, detail, results } as the C library gave them.
sub replay_row {
    my ($row) = @_;
    my $entry = $TABLE{ $row->{name} } or croak "no public sub for $row->{name}";
    my $width = $row->{type} eq 'f32' ? 32 : 64;
    my $name  = $entry->{sub} . ( $width == 32 ? '_f32' : q{} );
    my $code  = Math::RiceMath::SpectralCore->can($name) or croak "no sub $name";
    my @got;
    my $ok = eval { @got = $entry->{run}->( $code, _items( $row->{args} ) ); 1 };
    if ( !$ok ) {
        my $err = $@;
        croak $err if !ref $err || !$err->can('status');
        return { status => $err->status, detail => $err->{field} // q{-}, results => q{-} };
    }
    my @text = map { $entry->{integer} ? "i$_" : num_to_bits( $_, $width ) } @got;
    return { status => 0, detail => q{-}, results => @text ? join q{,}, @text : q{-} };
}

1;

__END__

=head1 NAME

Replay - helper of the fixture replay test of the Perl dist

=head1 DESCRIPTION

Reads the results file of the Rust core and runs each row through the public subs of
L<Math::RiceMath::SpectralCore>.

=cut
