use strict;
use warnings;

use Test2::V0;
use File::Find ();
use File::Spec ();
use FindBin ();

my $root = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );

my %on_disk;
File::Find::find(
    {
        no_chdir => 1,
        wanted   => sub {
            return if -d $File::Find::name;
            my $rel = File::Spec->abs2rel( $File::Find::name, $root );
            $on_disk{$rel} = 1;
        },
    },
    $root,
);

open my $fh, '<', File::Spec->catfile( $root, 'MANIFEST' ) or die "MANIFEST: $!";
my @listed = grep { length } map { s/\s+\z//r } <$fh>;
close $fh;
my %listed = map { $_ => 1 } @listed;

my @unlisted = grep { !$listed{$_} } sort keys %on_disk;
is( \@unlisted, [], 'every file of perl/ is in MANIFEST' );
my @missing = grep { !-e File::Spec->catfile( $root, $_ ) } @listed;
is( \@missing, [], 'every MANIFEST line exists' );

my $cargo = File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' );
open my $cf, '<', $cargo or die "Cargo.toml: $!";
my ($version) = map { /^version\s*=\s*"([^"]+)"/ ? $1 : () } <$cf>;
close $cf;

ok( lives { require Math::RiceMath::SpectralCore }, 'the module loads' );
is( $Math::RiceMath::SpectralCore::VERSION, $version, '$VERSION equals Cargo.toml' );

done_testing;
