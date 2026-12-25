package main;

use strict;
use warnings;

use Carp qw(croak);
use Test2::V0;
use FindBin ();
use lib "$FindBin::Bin/../lib", "$FindBin::Bin/lib";
use Replay ();

# The variable is required: without it the test dies with a message that names it.
my $path = Replay::results_path();

my $data = Replay::read_results($path);
my @rows = @{ $data->{rows} };

my %seen;
my @diff;
for my $row (@rows) {
    $seen{ $row->{name} }++;
    my $got  = Replay::replay_row($row);
    my @same = grep { $got->{$_} ne $row->{$_} } qw(status detail results);
    next if !@same;
    push @diff,
        "$row->{case}: differs in @same: expected $row->{status}/$row->{detail}/$row->{results}, "
        . "got $got->{status}/$got->{detail}/$got->{results}";
}

note 'replayed R lines: ' . scalar @rows;
note 'END count: ' . ( $data->{end} // 'missing' );
note 'differences: ' . scalar @diff;
note $_ for @diff[ 0 .. ( @diff > 10 ? 9 : $#diff ) ];

is( \@diff,       [],           'every R line has the same status, bits and detail field' );
is( scalar @rows, $data->{end}, 'the R count equals END' );

my %names;
open my $fh, '<', "$FindBin::Bin/../../tests/fixtures/values.tsv" or croak "fixtures: $!";
my @lines = <$fh>;
close $fh or croak "close: $!";
for my $line (@lines) {
    next if $line =~ /\A\#|\Afunction\t/xms;
    my ($n) = split /\t/xms, $line;
    $names{$n}++;
}
is( [ grep { !$seen{$_} } sort keys %names ], [], 'every fixture function has an R line' );
is( [ sort keys %seen ], [ Replay::functions() ], 'the table covers every function of the file' );

like(
    dies { local $ENV{RICEMATH_SPECTRAL_CORE_RESULTS} = q{}; Replay::results_path() },
    qr/RICEMATH_SPECTRAL_CORE_RESULTS/,
    'an unset variable gives a message that names it'
);

done_testing;

1;
