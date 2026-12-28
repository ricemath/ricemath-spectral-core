package main;

use strict;
use warnings;
use Carp qw(croak);

use Test2::V0;
use File::Spec ();
use File::Temp ();
use FindBin    ();

my $root = File::Spec->catdir( $FindBin::Bin, File::Spec->updir, File::Spec->updir );
my $lib  = File::Spec->catdir( $FindBin::Bin, File::Spec->updir, 'lib' );

# Blocks that are no program. Each entry gives the reason.
my %NOT_A_PROGRAM = ();

sub slurp {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "$path: $!";
    return $text;
}

sub trim_end {
    my ($text) = @_;
    $text =~ s/\s+\z//xms;
    return $text;
}

my $doc = slurp( File::Spec->catfile( $root, 'docs', 'perl.md' ) );
my $dir = File::Temp->newdir();

my @inc   = ( "-I$lib", map {"-I$_"} @INC );
my $count = 0;

while ( $doc =~ /^```perl\n(.*?)^```\n(.*?)(?=^```perl\n|\z)/gmxs ) {
    my ( $code, $tail ) = ( $1, $2 );
    $count++;
    my $line = 1 + ( () = substr( $doc, 0, $-[0] ) =~ /\n/gxms );
    my $name = "perl block $count (line $line)";

    next if exists $NOT_A_PROGRAM{$count};

    # The expected output is a text block or an Output: line that follows the block.
    my ( $expected, $is_text );
    my $skip      = qr/(?:[ \t]*\n|<!--[^\n]*-->\n)*/xms;
    my $line_form = qr/Output:[ \t]*(.*)\n/xms;
    my $text_form = qr/```text\n(.*?)^```/xms;
    if ( $tail =~ /\A$skip(?:$line_form|$text_form)/xms ) {
        $is_text  = defined $2;
        $expected = $is_text ? $2 : $1;
    }

    my $file = File::Spec->catfile( $dir, "block_$count.pl" );
    open my $out, '>', $file or croak "$file: $!";
    print {$out} $code or croak "$file: $!";
    close $out         or croak "$file: $!";

    open my $run, q{-|}, $^X, @inc, $file or croak "run: $!";
    local $/ = undef;
    my $got = <$run>;
    close $run;
    my $status = $? >> 8;
    $got //= q{};

    is( $status, 0, "$name runs as a program with exit code 0" );
    next if !defined $expected;

    is( trim_end($got), trim_end($expected), "$name prints the output of the document" );
}

ok( $count > 0, 'the document has perl blocks' );

done_testing;

1;
