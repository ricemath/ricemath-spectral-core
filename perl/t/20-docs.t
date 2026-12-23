package main;

use strict;
use warnings;
use Carp qw(croak);

use Test2::V0;
use File::Spec ();
use FindBin    ();
use lib "$FindBin::Bin/../lib";
use Math::RiceMath::SpectralCore ();

my $root = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );

sub slurp {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "$path: $!";
    return $text;
}

my $script = File::Spec->catfile( $root, 'examples', 'example.pl' );
my $doc    = slurp( File::Spec->catfile( $root, File::Spec->updir, 'docs', 'perl.md' ) );
my $code   = slurp($script);

# The example runs with the same module path as this test.
my @inc = map {"-I$_"} @INC;
open my $run, q{-|}, $^X, @inc, $script or croak "run: $!";
local $/ = undef;
my $got = <$run>;
close $run or croak "the example failed: $?";

my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ($expected) = $doc =~ /\Q$marker\E\s*\n```text\n(.*?)```/xms;
ok( defined $expected, 'the document has the marker and a text block' );

my @got_lines = split /\n/xms, $got;
my @exp_lines = split /\n/xms, $expected // q{};
is( scalar @got_lines, scalar @exp_lines, 'same number of output lines' );
for my $i ( 0 .. $#got_lines ) {
    is( $exp_lines[$i], $got_lines[$i], 'output line ' . ( $i + 1 ) . " equals the document" );
}

my ($after) = $doc              =~ /\n\#\# \s Example\n(.*)/xms;
my ($block) = ( $after // q{} ) =~ /```perl\n(.*?)```/xms;
is( $block, $code, 'the perl block of the Example section equals the script' );

my @missing = grep { $doc !~ /\b\Q$_\E\b/xms } @Math::RiceMath::SpectralCore::EXPORT_OK;
is( \@missing, [], 'the document names every name of EXPORT_OK' );

done_testing;

1;
