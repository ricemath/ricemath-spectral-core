package main;

use strict;
use warnings;

use Carp qw(croak);
use Test2::V0;
use FindBin ();
use lib "$FindBin::Bin/../lib";
use Math::RiceMath::SpectralCore qw(
    polar dft_direct dft_direct_u fft fft_u rfft rfft_u irfft irfft_u fft_scratch_len next_fast_len
    polar_f32 dft_direct_f32 dft_direct_u_f32 fft_f32 fft_u_f32 rfft_f32 rfft_u_f32 irfft_f32
    irfft_u_f32 fft_scratch_len_f32 next_fast_len_f32
);

# Each row: bits, function, arguments, expected result as comma-separated hexadecimal bits
# (an integer result is a decimal number). The bits are from one run of the Rust core
# (through the C library) for these inputs; a result is flattened in key order for a hash.
my @ROWS = (
    [   64, 'polar',
        [ [ -2, 2 ], [ 1, 1, 0 ] ],
        'cd3b7f669ea00640,ffffffffffffef3f,d221337f7cd90240,cb3b7f669ea0d63f'
    ],
    [   64, 'polar',
        [ [ 3, -4 ], [ '0.5', '0.25', '0.125' ] ],
        '0000000000001440,d8bd53f5c604de3f,4fbb610567acedbf,8182dbc217a3c23f'
    ],
    [   64,
        'dft_direct',
        [ [ [ 1, '0.5' ], [ -2, 3 ], [ '0.25', -1 ], [ 4, 2 ], [ '-0.5', '1.5' ] ], 0, 0 ],
        '0000000000000640,0000000000001840,c2d0aed28e610cc0,574dc6616fd91240,9febab6134242040,ee81445cbc1016c0,e1acc499883be33f,48840e7c89c9c2bf,f40872da24fe06c0,85ae4273cd6404c0'
    ],
    [   64,
        'dft_direct',
        [ [ [ 0, 1 ], [ 1, 0 ], [ 2, -2 ], [ 3, 1 ] ], 1, 1 ],
        '0000000000000840,0000000000000000,fcffffffffffdfbf,000000000000e03f,000000000000f0bf,feffffffffffefbf,fffffffffffff7bf,0000000000000440'
    ],
    [   64,
        'dft_direct_u',
        [   [ [ 0,     1 ],     [ 1,     0 ],     [ 2,     -2 ],    [ 3,     1 ] ],
            [ [ '0.1', '0.2' ], [ '0.3', '0.4' ], [ '0.5', '0.6' ], [ '0.7', '0.8' ] ],
            0, 2
        ],
        '000000000000f83f,0000000000000000,000000000000e8bf,000000000000f43f,000000000000e0bf,010000000000e0bf,010000000000d0bf,000000000000d03f,e07a14ae47e1aa3f,343333333333b33f,0000000000000000,f6285c8fc2f5b03f,5c8fc2f5285caf3f,d8d47e70c72d35bc,e07a14ae47e1aa3f,343333333333b33f,ecf3a84ff10f3fbc,f6285c8fc2f5b03f,5c8fc2f5285caf3f,153e54be53c423bc'
    ],
    [   64,
        'dft_direct_u',
        [ [ [ 0, 1 ], [ 1, 0 ], [ 2, -2 ], [ 3, 1 ] ], [ [ '0.1', '0.2' ] ], 1, 0 ],
        '000000000000f83f,0000000000000000,fcffffffffffcfbf,000000000000d03f,000000000000e0bf,feffffffffffdfbf,ffffffffffffe7bf,000000000000f43f,7c14ae47e17a643f,7c14ae47e17a843f,0000000000000000,9b9999999999793f,9c9999999999793f,ab10ff596cf1103c,7c14ae47e17a643f,7c14ae47e17a843f,ab10ff596cf1203c,9b9999999999793f,9c9999999999793f,aa10ff596cf1103c'
    ],
    [   64,
        'fft',
        [ [ [ 1, '0.5' ], [ -2, 3 ], [ '0.25', -1 ], [ 4, 2 ], [ '-0.5', '1.5' ] ], 0, 0 ],
        '0000000000000640,0000000000001840,c2d0aed28e610cc0,574dc6616fd91240,9febab6134242040,ee81445cbc1016c0,e1acc499883be33f,48840e7c89c9c2bf,f40872da24fe06c0,85ae4273cd6404c0'
    ],
    [   64,
        'fft',
        [ [ [ 0, 1 ], [ 1, 0 ], [ 2, -2 ], [ 3, 1 ] ], 1, 2 ],
        '0000000000001840,0000000000000000,000000000000f0bf,000000000000f03f,00000000000000c0,00000000000000c0,00000000000008c0,0000000000001440'
    ],
    [   64,
        'fft_u',
        [ [ [ 0, 1 ], [ 1, 0 ], [ 2, -2 ], [ 3, 1 ] ], [ [ '0.1', '0.2' ] ], 0, 1 ],
        '0000000000000840,0000000000000000,000000000000f8bf,0000000000000440,000000000000f0bf,000000000000f0bf,000000000000e0bf,000000000000e03f,7c14ae47e17a843f,7c14ae47e17aa43f,0000000000000000,9b9999999999993f,9b9999999999993f,0000000000000000,7c14ae47e17a843f,7c14ae47e17aa43f,0000000000000000,9b9999999999993f,9b9999999999993f,0000000000000000'
    ],
    [   64, 'fft_u',
        [   [ [ 1, '0.5' ], [ -2, 3 ], [ '0.25', -1 ], [ 4, 2 ], [ '-0.5', '1.5' ] ],
            [   [ '0.1', '0.2' ], [ '0.3', '0.4' ], [ '0.5', '0.6' ], [ '0.7', '0.8' ], [ '0.9', 1 ]
            ],
            1, 0
        ],
        '9a9999999999e13f,343333333333f33f,5d3a5b48ea64e2bf,6b58355ca450e0bf,68e16d5ca7c5be3f,0d3a1760420f9ebf,32acac0287d3f93f,bf349d16fda6f1bf,cf73254272b4e6bf,58150a36b228ee3f,4c37894160e5b03f,bc490c022b87b63f,0000000000000000,d44d62105839b43f,343333333333b33f,77fd19783f4b453f,d44d62105839b43f,343333333333b33f,dd6574d5f68c66bf,d44d62105839b43f,343333333333b33f,dd6574d5f68c663f,d44d62105839b43f,343333333333b33f,77fd19783f4b45bf'
    ],
    [   64,
        'rfft',
        [ [ 1, 2, 3, 4, 5, 6 ], 0 ],
        '0000000000003540,0000000000000000,faffffffffff07c0,7e39422edcc81440,00000000000008c0,a04c58e87ab6fb3f,00000000000008c0,0000000000000000'
    ],
    [   64,
        'rfft',
        [ [ '0.5', '-1.5', '2.25', 3 ], 1 ],
        '0000000000000140,0000000000000000,000000000000ecbf,0000000000000240,000000000000e43f,0000000000000000'
    ],
    [   64,
        'rfft_u',
        [ [ 1, 2, 3, 4, 5, 6 ], [ '0.1', '0.2', '0.3', '0.4', '0.5', '0.6' ], 0 ],
        '0000000000003540,0000000000000000,faffffffffff07c0,7e39422edcc81440,00000000000008c0,a04c58e87ab6fb3f,00000000000008c0,0000000000000000,1f85eb51b81eed3f,0000000000000000,0000000000000000,b81e85eb51b8d63f,c3f5285c8fc2e13f,e2d4f09e77bcb13f,b91e85eb51b8d63f,c2f5285c8fc2e13f,e4d4f09e77bcb1bf,1f85eb51b81eed3f,0000000000000000,0000000000000000'
    ],
    [   64,
        'rfft_u',
        [ [ '0.5', '-1.5', '2.25', 3 ], ['0.5'], 2 ],
        '000000000000f13f,0000000000000000,000000000000dcbf,000000000000f23f,000000000000d43f,0000000000000000,000000000000b03f,0000000000000000,0000000000000000,000000000000a03f,000000000000a03f,0000000000000000,000000000000b03f,0000000000000000,0000000000000000'
    ],
    [   64, 'irfft',
        [ [ [ 10, 0 ], [ -2, 2 ], [ -2, 0 ] ], 0, 4 ],
        '000000000000f03f,0000000000000040,0000000000000840,0000000000001040'
    ],
    [   64,
        'irfft',
        [ [ [ 1, 0 ], [ 2, 1 ], [ 3, -1 ], [ 4, 0 ] ], 1, 6 ],
        '7b690b99b17e1840,3c2c0c70bd20fabf,cb3b7f669ea0f6bf,3f2c0c70bd20dabf,cf3b7f669ea0f63f,3c2c0c70bd20fabf'
    ],
    [   64,
        'irfft_u',
        [ [ [ 10, 0 ], [ -2, 2 ], [ -2, 0 ] ], [ [ '0.1', '0.2' ] ], 0, 4 ],
        '000000000000f03f,0000000000000040,0000000000000840,0000000000001040,4b68dbec7c5aaf3f,9014ff7a2427bb3f,4b68dbec7c5aaf3f,9014ff7a2427bb3f'
    ],
    [   64,
        'irfft_u',
        [   [ [ 1,     0 ],     [ 2,     1 ],     [ 3,     -1 ],    [ 4,     0 ] ],
            [ [ '0.1', '0.2' ], [ '0.3', '0.4' ], [ '0.5', '0.6' ], [ '0.7', '0.8' ] ],
            2, 6
        ],
        '0000000000002e40,fcffffffffff0fc0,a84c58e87ab60bc0,000000000000f0bf,ac4c58e87ab60b40,fcffffffffff0fc0,6dbc480033d2f53f,47723ff47ec9f83f,48723ff47ec9f83f,6dbc480033d2f53f,47723ff47ec9f83f,48723ff47ec9f83f'
    ],
    [ 64, 'fft_scratch_len', [12],                       '24' ],
    [ 64, 'fft_scratch_len', [17],                       '273' ],
    [ 64, 'next_fast_len',   [7],                        '8' ],
    [ 64, 'next_fast_len',   [1000003],                  '1012500' ],
    [ 32, 'polar',           [ [ -2, 2 ], [ 1, 1, 0 ] ], 'f3043540,ffff7f3f,e4cb1640,f304b53e' ],
    [   32, 'polar',
        [ [ 3, -4 ], [ '0.5', '0.25', '0.125' ] ],
        '0000a040,3926f03e,38636dbf,be18153e'
    ],
    [   32,
        'dft_direct',
        [ [ [ 1, '0.5' ], [ -2, 3 ], [ '0.25', -1 ], [ 4, 2 ], [ '-0.5', '1.5' ] ], 0, 0 ],
        '00003040,0000c040,760c63c0,7acb9640,a3210141,e485b0c0,46dc193f,404c16be,29f137c0,6b2623c0'
    ],
    [   32, 'dft_direct',
        [ [ [ 0, 1 ], [ 1, 0 ], [ 2, -2 ], [ 3, 1 ] ], 1, 1 ],
        '00004040,00000000,030000bf,0000003f,000080bf,010080bf,0200c0bf,00002040'
    ],
    [   32,
        'dft_direct_u',
        [   [ [ 0,     1 ],     [ 1,     0 ],     [ 2,     -2 ],    [ 3,     1 ] ],
            [ [ '0.1', '0.2' ], [ '0.3', '0.4' ], [ '0.5', '0.6' ], [ '0.7', '0.8' ] ],
            0, 2
        ],
        '0000c03f,00000000,000040bf,0000a03f,000000bf,fdffffbe,000080be,0000803e,3d0a573d,9a99993d,00000000,15ae873d,48e17a3d,6e496130,3d0a573d,9a99993d,da35a530,15ae873d,48e17a3d,8344d22f'
    ],
    [   32,
        'dft_direct_u',
        [ [ [ 0, 1 ], [ 1, 0 ], [ 2, -2 ], [ 3, 1 ] ], [ [ '0.1', '0.2' ] ], 1, 0 ],
        '0000c03f,00000000,030080be,0000803e,000000bf,010000bf,020040bf,0000a03f,0bd7233b,0bd7233c,00000000,cecccc3b,cdcccc3b,bc3a34af,0bd7233b,0bd7233c,bc3ab4af,cecccc3b,cdcccc3b,bc3a34af'
    ],
    [   32,
        'fft',
        [ [ [ 1, '0.5' ], [ -2, 3 ], [ '0.25', -1 ], [ 4, 2 ], [ '-0.5', '1.5' ] ], 0, 0 ],
        '00003040,0000c040,760c63c0,7acb9640,a3210141,e485b0c0,46dc193f,404c16be,29f137c0,6b2623c0'
    ],
    [   32, 'fft',
        [ [ [ 0, 1 ], [ 1, 0 ], [ 2, -2 ], [ 3, 1 ] ], 1, 2 ],
        '0000c040,00000000,000080bf,0000803f,000000c0,000000c0,000040c0,0000a040'
    ],
    [   32,
        'fft_u',
        [ [ [ 0, 1 ], [ 1, 0 ], [ 2, -2 ], [ 3, 1 ] ], [ [ '0.1', '0.2' ] ], 0, 1 ],
        '00004040,00000000,0000c0bf,00002040,000080bf,000080bf,000000bf,0000003f,0cd7233c,0bd7233d,00000000,cecccc3c,cecccc3c,00000000,0cd7233c,0bd7233d,00000000,cecccc3c,cecccc3c,00000000'
    ],
    [   32, 'fft_u',
        [   [ [ 1, '0.5' ], [ -2, 3 ], [ '0.25', -1 ], [ 4, 2 ], [ '-0.5', '1.5' ] ],
            [   [ '0.1', '0.2' ], [ '0.3', '0.4' ], [ '0.5', '0.6' ], [ '0.7', '0.8' ], [ '0.9', 1 ]
            ],
            1, 0
        ],
        'cdcc0c3f,9a99993f,542713bf,238502bf,3d2df63d,007af0bc,389cce3f,ea378dbf,92a335bf,9045713f,022b873d,5939b43d,00000000,c1caa13d,9a99993d,f1592a3a,c1caa13d,9a99993d,be6734bb,c1caa13d,9a99993d,be67343b,c1caa13d,9a99993d,f1592aba'
    ],
    [   32, 'rfft',
        [ [ 1, 2, 3, 4, 5, 6 ], 0 ],
        '0000a841,00000000,030040c0,e246a640,ffff3fc0,deb3dd3f,000040c0,00000000'
    ],
    [   32, 'rfft',
        [ [ '0.5', '-1.5', '2.25', 3 ], 1 ],
        '00000840,00000000,000060bf,00001040,0000203f,00000000'
    ],
    [   32,
        'rfft_u',
        [ [ 1, 2, 3, 4, 5, 6 ], [ '0.1', '0.2', '0.3', '0.4', '0.5', '0.6' ], 0 ],
        '0000a841,00000000,030040c0,e246a640,ffff3fc0,deb3dd3f,000040c0,00000000,c4f5683f,00000000,00000000,90c2b53e,7b140e3f,c0e38d3d,8fc2b53e,7c140e3f,c0e38dbd,c4f5683f,00000000,00000000'
    ],
    [   32,
        'rfft_u',
        [ [ '0.5', '-1.5', '2.25', 3 ], ['0.5'], 2 ],
        '0000883f,00000000,0000e0be,0000903f,0000a03e,00000000,0000803d,00000000,00000000,0000003d,0000003d,00000000,0000803d,00000000,00000000'
    ],
    [   32, 'irfft',
        [ [ [ 10, 0 ], [ -2, 2 ], [ -2, 0 ] ], 0, 4 ],
        '0000803f,00000040,00004040,00008040'
    ],
    [   32, 'irfft',
        [ [ [ 1, 0 ], [ 2, 1 ], [ 3, -1 ], [ 4, 0 ] ], 1, 6 ],
        '8cf5c340,ee05d1bf,f404b5bf,eb05d1be,f304b53f,ed05d1bf'
    ],
    [   32, 'irfft_u',
        [ [ [ 10, 0 ], [ -2, 2 ], [ -2, 0 ] ], [ [ '0.1', '0.2' ] ], 0, 4 ],
        '0000803f,00000040,00004040,00008040,e8d37a3d,2439d93d,e8d37a3d,2439d93d'
    ],
    [   32,
        'irfft_u',
        [   [ [ 1,     0 ],     [ 2,     1 ],     [ 3,     -1 ],    [ 4,     0 ] ],
            [ [ '0.1', '0.2' ], [ '0.3', '0.4' ], [ '0.5', '0.6' ], [ '0.7', '0.8' ] ],
            2, 6
        ],
        '00007041,020080c0,d9b35dc0,000080bf,d8b35d40,010080c0,9891ae3f,f84bc63f,f84bc63f,9891ae3f,f84bc63f,f84bc63f'
    ],
    [ 32, 'fft_scratch_len', [12],      '24' ],
    [ 32, 'fft_scratch_len', [17],      '273' ],
    [ 32, 'next_fast_len',   [7],       '8' ],
    [ 32, 'next_fast_len',   [1000003], '1012500' ],
);

sub flat {
    my ($value) = @_;
    return map { flat($_) } @{$value}                       if ref $value eq 'ARRAY';
    return map { flat( $value->{$_} ) } sort keys %{$value} if ref $value eq 'HASH';
    return $value;
}

sub bits_of {
    my ( $bits, $name, @value ) = @_;
    return join q{,}, @value if $name =~ /len/xms;
    my $letter = $bits == 32 ? 'f' : 'd';
    return join q{,}, map { unpack 'H*', pack $letter, $_ } @value;
}

for my $row (@ROWS) {
    my ( $bits, $name, $args, $expected ) = @{$row};
    my $full = $bits == 32 ? "${name}_f32" : $name;
    my $code = Math::RiceMath::SpectralCore->can($full);
    my @got  = map { flat($_) } $code->( @{$args} );
    is( bits_of( $bits, $name, @got ), $expected, "$full returns the Rust bits" );
}

# One error case per module: the class and the fields of the C detail.
my @ERRORS = (
    [   'uncertainty',  sub { polar( [ 9**9**9, 0 ], [ 1, 1, 0 ] ) },
        'InvalidInput', 1, 'invalid_input', 'value', 'must be finite',
    ],
    [   'dft', sub { dft_direct_u( [ [ 1, 0 ], [ 2, 0 ] ], [ [ -1, 1 ] ], 0, 0 ) },
        'InvalidInput', 1, 'invalid_input', 'std_dev', 'must be finite and not negative',
    ],
    [   'fourier', sub { irfft( [ [ 1, 0 ] ], 0, 4 ) },
        'Length',  2, 'length', 'x', 'length 1, expected 3',
    ],
    [   'fourier norm', sub { fft( [ [ 1, 0 ] ], 0, 9 ) },
        'InvalidInput', 1, 'invalid_input', 'norm',
        'must be 0 (backward), 1 (ortho) or 2 (forward)',
    ],
);

for my $case (@ERRORS) {
    my ( $label, $code, $class, $status, $kind_name, $field, $reason ) = @{$case};
    my $error = dies { $code->() };
    my $full  = "Math::RiceMath::SpectralCore::Error::$class";
    isa_ok( $error, [ $full, 'Math::RiceMath::SpectralCore::Error' ], "$label throws $class" );
    is( {   status    => $error->status,
            kind      => $error->kind,
            kind_name => $error->kind_name,
            field     => $error->field,
            reason    => $error->reason,
        },
        {   status    => $status,
            kind      => $status,
            kind_name => $kind_name,
            field     => $field,
            reason    => $reason,
        },
        "$label has the fields of the C detail",
    );
    like( "$error", qr/\Q$field\E/xms, "$label stringifies to the message" );
}

# The loader names both places when the library is missing.
{
    local $ENV{RICEMATH_SPECTRAL_CORE_LIB} = '/nonexistent/lib.so';
    my @list = Math::RiceMath::SpectralCore::FFI->library_candidates;
    is( $list[0], '/nonexistent/lib.so', 'the environment path comes first' );
    like( $list[1], qr{target/release/libricemath_spectral_core_capi}xms,
        'the built path is next' );
}

# Every name of @EXPORT_OK has POD.
my $pm = $INC{'Math/RiceMath/SpectralCore.pm'};
open my $fh, '<', $pm or croak "open: $!";
my $text = do { local $/ = undef; <$fh> };
close $fh or croak "close: $!";
for my $name (@Math::RiceMath::SpectralCore::EXPORT_OK) {
    like( $text, qr/^=head2\s+\Q$name\E\s*$/xms, "$name has POD" );
}
like( $text, qr/^=head1\s+ERRORS\s*$/xms, 'ERRORS has POD' );

done_testing;

1;
