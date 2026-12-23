package main;

use strict;
use warnings;
use Carp qw(croak);

use Test2::V0;
use File::Spec            ();
use File::Temp            ();
use FindBin               ();

my $make = $ENV{MAKE} // 'make';
my $have = system("$make -v >/dev/null 2>&1") == 0;
skip_all('make is not installed') if !$have;

my $src = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );
my $tmp = File::Temp->newdir( TEMPLATE => 'rm-dist-XXXXXX', TMPDIR => 1, CLEANUP => 1 );
my $dir = File::Spec->catdir( "$tmp", 'perl' );
system( "cp", "-R", $src, $dir ) == 0 or croak "copy failed";

# Each step runs in the temporary copy, never in the tree.
sub step {
    my (@cmd) = @_;
    my $pid = fork;
    croak 'fork failed' if !defined $pid;
    if ( !$pid ) {
        chdir $dir or exit 255;
        open STDOUT, '>', File::Spec->devnull or exit 255;
        open STDERR, '>&', \*STDOUT           or exit 255;
        exec @cmd or exit 255;
    }
    waitpid $pid, 0;
    return $? >> 8;
}

is( step( $^X, 'Makefile.PL' ), 0, 'perl Makefile.PL works' );
is( step( $make, 'distcheck' ), 0, 'make distcheck works' );
is( step( $make, 'dist' ),      0, 'make dist works' );
my @tar = glob File::Spec->catfile( $dir, '*.tar.gz' );
is( scalar @tar, 1, 'one dist tarball' );

done_testing;
