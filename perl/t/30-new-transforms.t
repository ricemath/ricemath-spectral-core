package main;

use strict;
use warnings;

use Test2::V0;
use FindBin ();
use lib "$FindBin::Bin/../lib";
use Math::RiceMath::SpectralCore qw(
    rfftn irfftn rfftn_u irfftn_u rfftn_scratch_len irfftn_scratch_len
    hartley hartley_u inverse_hartley mdct imdct walsh_hadamard inverse_walsh_hadamard
    real_transform inverse_real_transform hartley_f32 walsh_hadamard_f32
);

sub near {
    my ( $got, $want ) = @_;
    return 0 if @{$got} != @{$want};
    for my $i ( 0 .. $#{$want} ) {
        return 0 if abs( $got->[$i] - $want->[$i] ) > 1e-9;
    }
    return 1;
}

my $invalid = ['Math::RiceMath::SpectralCore::Error::InvalidInput'];

# The values here follow from the definitions of the transforms.
ok( near( hartley( [ 1, 0, 0, 0 ], 0 ), [ 1, 1, 1, 1 ] ), 'hartley of an impulse is all ones' );
ok( near( inverse_hartley( hartley( [ 1, 2, 3, 4, 5 ], 0 ), 0 ), [ 1, 2, 3, 4, 5 ] ),
    'inverse_hartley undoes hartley' );
ok( near( hartley_f32( [ 1, 0, 0, 0 ], 0 ), [ 1, 1, 1, 1 ] ), 'the float twin gives the same' );

my ( $h, $hs ) = hartley_u( [ 1, 0, 0, 0 ], [ 1, 1, 1, 1 ], 0 );
ok( near( $h,  [ 1, 1, 1, 1 ] ), 'hartley_u value' );
ok( near( $hs, [ 2, 2, 2, 2 ] ), 'hartley_u std_dev is the root of the sum of squares' );

ok( near( walsh_hadamard( [ 1, 1, 1, 1 ], 0, 0 ), [ 4, 0, 0, 0 ] ), 'walsh_hadamard of ones' );
ok( near( inverse_walsh_hadamard( walsh_hadamard( [ 1, 2, 3, 4 ], 1, 1 ), 1, 1 ), [ 1, 2, 3, 4 ] ),
    'inverse_walsh_hadamard undoes it in sequency order'
);
ok( near( walsh_hadamard_f32( [ 1, 1, 1, 1 ], 0, 0 ), [ 4, 0, 0, 0 ] ), 'float twin' );

my $block = mdct( [ 1, 2, 3, 4 ], [ 1, 1, 1, 1 ] );
is( scalar @{$block},                            2, 'mdct gives N values for 2N samples' );
is( scalar @{ imdct( $block, [ 1, 1, 1, 1 ] ) }, 4, 'imdct gives 2N values for N values' );

my @shape = ( 2, 2 );
my @axes  = ( 0, 1 );
my $half  = rfftn( [ 1, 2, 3, 4 ], \@shape, \@axes, 0 );
is( scalar @{$half}, 4, 'rfftn keeps n/2+1 values on the last axis' );
ok( near( [ map { $_->[0] } @{$half} ],        [ 10, -2, -4, 0 ] ), 'rfftn real parts' );
ok( near( irfftn( $half, \@shape, \@axes, 0 ), [ 1,   2,  3, 4 ] ), 'irfftn undoes rfftn' );
my ( $v, $var ) = rfftn_u( [ 1, 2, 3, 4 ], 1, \@shape, \@axes, 0 );
is( scalar @{$var}, 4, 'rfftn_u gives a variance for each output' );
my ( $r, $rs ) = irfftn_u( $half, [ map { [ 1, 1 ] } @{$half} ], \@shape, \@axes, 0 );
is( scalar @{$rs}, 4, 'irfftn_u gives a std_dev for each output' );
ok( rfftn_scratch_len( \@shape, \@axes ) > 0,  'rfftn_scratch_len' );
ok( irfftn_scratch_len( \@shape, \@axes ) > 0, 'irfftn_scratch_len' );

# DCT and DST types V to VIII use the kinds 8 to 15 of real_transform.
for my $kind ( 8 .. 15 ) {
    my $y = real_transform( [ 1, 2, 3, 4 ], $kind, 0 );
    ok( near( inverse_real_transform( $y, $kind, 0 ), [ 1, 2, 3, 4 ] ), "kind $kind round trip" );
}

isa_ok(
    dies { hartley( [], 0 ) },
    ['Math::RiceMath::SpectralCore::Error::Length'],
    'empty hartley input'
);
isa_ok( dies { walsh_hadamard( [ 1, 2, 3 ], 0, 0 ) },      $invalid, 'walsh_hadamard needs 2^k' );
isa_ok( dies { mdct( [ 1, 2, 3 ], [ 1, 1, 1 ] ) },         $invalid, 'mdct needs an even length' );
isa_ok( dies { rfftn( [ 1, 2, 3, 4 ], \@shape, [5], 0 ) }, $invalid, 'an axis outside the shape' );

done_testing;

1;
