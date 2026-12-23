package main;

use strict;
use warnings;

use FindBin ();
use lib "$FindBin::Bin/../lib";
use Math::RiceMath::SpectralCore qw(fft rfft rfftfreq next_fast_len polar);

my $y = fft( [ [ 1, 0 ], [ 2, 0 ], [ 3, 0 ], [ 4, 0 ] ], 0, 0 );
print 'fft: ', join( q{ }, map {"($_->[0], $_->[1])"} @{$y} ), "\n";

my $h = rfft( [ 1, 0, -1, 0 ], 0 );
print 'rfft: ', join( q{ }, map {"($_->[0], $_->[1])"} @{$h} ), "\n";

print 'rfftfreq: ',      join( q{ }, @{ rfftfreq( 8, 0.5 ) } ), "\n";
print 'next_fast_len: ', next_fast_len(13),                     "\n";

my $p = polar( [ 3, 4 ], [ 0.01, 0.01, 0 ] );
printf "polar: amplitude %.1f phase %.4f\n", $p->{amplitude}, $p->{phase};

my $ok = eval { fft( [ [ 1, 0 ], [ 2, 0 ] ], 5, 0 ); 1 };
if ( !$ok && ref $@ && $@->isa('Math::RiceMath::SpectralCore::Error') ) {
    print 'error: ', ref $@, ' status ', $@->status, "\n";
}

1;
