package main;

use strict;
use warnings;

use Carp qw(croak);
use Test2::V0;
use FindBin ();
use lib "$FindBin::Bin/../lib";
use Math::RiceMath::SpectralCore qw(
    fftn_scratch_len fftn fftn_u fftfreq rfftfreq fftshift ifftshift
    real_scratch_len real_transform inverse_real_transform real_transform_u
    transform_axes_scratch_len transform_axes transform_axes_u
    fft_batch_scratch_len fft_batch fft_batch_u
    fftn_scratch_len_f32 fftn_f32 fftn_u_f32 fftfreq_f32 rfftfreq_f32 fftshift_f32 ifftshift_f32
    real_scratch_len_f32 real_transform_f32 inverse_real_transform_f32 real_transform_u_f32
    transform_axes_scratch_len_f32 transform_axes_f32 transform_axes_u_f32
    fft_batch_scratch_len_f32 fft_batch_f32 fft_batch_u_f32
);

# Each row: bits, function, arguments, expected result as comma-separated hexadecimal bits
# (a size is a decimal number). The bits are from one run of the Rust core (through the C
# library) for these inputs; a result is flattened in order, a list result one after the other.
my @ROWS = (
    [   64, 'fftn',
        [   [ [ 1, 0 ], [ 2, 1 ], [ 3, -1 ], [ 4, 0 ], [ 5, 2 ], [ 6, 0 ] ],
            [ 2,        3 ],
            [ 0,        1 ],
            0, 0
        ],
        '0000000000003540,0000000000000040,9865c242d7b3dd3f,5899b0d0f56ce73f,51262c743ddb19c0,52262c743ddb05c0,00000000000022c0,00000000000000c0,000000000000d8bc,000000000000f03f,000000000000dabc,000000000000f03f'
    ],
    [   64, 'fftn',
        [   [ [ '0.5', -1 ], [ -2, '0.25' ], [ 1, 1 ], [ 0, 3 ], [ -1, -1 ], [ 2, '0.5' ] ],
            [ 3, 2 ],
            [1], 1, 1
        ],
        'd96cdfcc76f8f0bf,d96cdfcc76f8e0bf,bf0a1f00c648fc3f,bf0a1f00c648ecbf,cc3b7f669ea0e63f,cc3b7f669ea00640,cc3b7f669ea0e63f,cc3b7f669ea0f6bf,cc3b7f669ea0e63f,cc3b7f669ea0d6bf,d96cdfcc76f800c0,d96cdfcc76f8f0bf'
    ],
    [   64, 'fftn_u',
        [   [ [ 1,     0 ], [ 2, 1 ], [ 3, -1 ], [ 4, 0 ], [ 5, 2 ], [ 6, 0 ] ],
            [ [ '0.1', '0.2' ] ],
            [ 2, 3 ],
            [ 0, 1 ],
            0, 0
        ],
        '0000000000003540,0000000000000040,9865c242d7b3dd3f,5899b0d0f56ce73f,51262c743ddb19c0,52262c743ddb05c0,00000000000022c0,00000000000000c0,000000000000d8bc,000000000000f03f,000000000000dabc,000000000000f03f,b81e85eb51b8ae3f,ba1e85eb51b8ce3f,0000000000000000,343333333333c33f,343333333333c33f,0000000000000000,343333333333c33f,343333333333c33f,0000000000000000,b81e85eb51b8ae3f,ba1e85eb51b8ce3f,0000000000000000,343333333333c33f,343333333333c33f,0000000000000000,343333333333c33f,343333333333c33f,0000000000000000'
    ],
    [   64, 'fftn_u',
        [   [ [ '0.5', -1 ], [ -2, '0.25' ], [ 1, 1 ], [ 0, 3 ], [ -1, -1 ], [ 2, '0.5' ] ],
            [   [ '0.1', '0.2' ],
                [ '0.3', '0.1' ],
                [ '0.2', '0.2' ],
                [ '0.1', '0.1' ],
                [ '0.4', '0.2' ],
                [ '0.3', '0.3' ]
            ],
            [ 3, 2 ],
            [0],
            1, 2
        ],
        '000000000000e03f,000000000000f0bf,0000000000000000,0000000000000e40,aa4c58e87ab6f3bf,5599b0d0f56ce73f,f5979b6806a914c0,54262c743ddb09c0,55262c743ddb0140,55262c743ddb05c0,524023bbccb7eabf,7865c242d7b3cd3f,e37a14ae47e1ca3f,ba1e85eb51b8be3f,0000000000000000,52b81e85eb51c83f,295c8fc2f528bc3f,0000000000000000,bb1e85eb51b8be3f,e27a14ae47e1ca3f,5e3f696eb39aaa3f,52b81e85eb51c83f,295c8fc2f528bc3f,0000000000000000,bb1e85eb51b8be3f,e27a14ae47e1ca3f,5e3f696eb39aaabf,52b81e85eb51c83f,295c8fc2f528bc3f,0000000000000000'
    ],
    [   64, 'fftfreq',
        [ '0.5', 5 ],
        '0000000000000000,9a9999999999d93f,9a9999999999e93f,9a9999999999e9bf,9a9999999999d9bf'
    ],
    [   64, 'fftfreq',
        [ 2, 4 ],
        '0000000000000000,000000000000c03f,000000000000d0bf,000000000000c0bf'
    ],
    [   64,       'rfftfreq',
        [ 6, 1 ], '0000000000000000,555555555555c53f,555555555555d53f,000000000000e03f'
    ],
    [ 64, 'rfftfreq', [ 5, '0.25' ], '0000000000000000,9a9999999999e93f,9a9999999999f93f' ],
    [   64,
        'fftshift',
        [ [ [ 1, 0 ], [ 2, 1 ], [ 3, -1 ], [ 4, 0 ], [ 5, 2 ], [ 6, 0 ] ], [ 2, 3 ], [1] ],
        '0000000000000840,000000000000f0bf,000000000000f03f,0000000000000000,0000000000000040,000000000000f03f,0000000000001840,0000000000000000,0000000000001040,0000000000000000,0000000000001440,0000000000000040'
    ],
    [   64,
        'fftshift',
        [   [ [ '0.5', -1 ], [ -2, '0.25' ], [ 1, 1 ], [ 0, 3 ], [ -1, -1 ], [ 2, '0.5' ] ],
            [ 3, 2 ],
            [ 0, 1 ]
        ],
        '0000000000000040,000000000000e03f,000000000000f0bf,000000000000f0bf,00000000000000c0,000000000000d03f,000000000000e03f,000000000000f0bf,0000000000000000,0000000000000840,000000000000f03f,000000000000f03f'
    ],
    [   64,
        'ifftshift',
        [ [ [ 1, 0 ], [ 2, 1 ], [ 3, -1 ], [ 4, 0 ], [ 5, 2 ], [ 6, 0 ] ], [ 2, 3 ], [1] ],
        '0000000000000040,000000000000f03f,0000000000000840,000000000000f0bf,000000000000f03f,0000000000000000,0000000000001440,0000000000000040,0000000000001840,0000000000000000,0000000000001040,0000000000000000'
    ],
    [   64,
        'ifftshift',
        [   [ [ '0.5', -1 ], [ -2, '0.25' ], [ 1, 1 ], [ 0, 3 ], [ -1, -1 ], [ 2, '0.5' ] ],
            [ 3, 2 ],
            [ 0, 1 ]
        ],
        '0000000000000000,0000000000000840,000000000000f03f,000000000000f03f,0000000000000040,000000000000e03f,000000000000f0bf,000000000000f0bf,00000000000000c0,000000000000d03f,000000000000e03f,000000000000f0bf'
    ],
    [   64, 'real_transform',
        [ [ 1, 2, 3, 4 ], 1, 0 ],
        '0000000000003440,21bf3b300d3c19c0,000000000000c0bc,1cc34daba0b1dcbf'
    ],
    [   64, 'real_transform',
        [ [ '0.5', -1, 2, 3, '1.5' ], 5, 1 ],
        '6ec263e4d86e0540,0d84dbf6d53806c0,f595b721581cc33f,0447e59af155ec3f,d9edbfc5259fec3f'
    ],
    [   64, 'inverse_real_transform',
        [ [ 1, 2, 3, 4 ], 1, 0 ],
        '1804e803cffff73f,e42733f9b434f2bf,26ec4eb1f8f0d43f,e4b944b8c13ac8bf'
    ],
    [   64, 'inverse_real_transform',
        [ [ '0.5', -1, 2, 3, '1.5' ], 6, 2 ],
        '54facbcdbbf12040,cbd5306a6b9121c0,884a7fb97937de3f,3e8a48ffbe660640,0000000000001040'
    ],
    [   64,
        'real_transform_u',
        [ [ 1, 2, 3, 4 ], [ '0.1', '0.2', '0.3', '0.4' ], 1, 0 ],
        '0000000000003440,21bf3b300d3c19c0,000000000000c0bc,1cc34daba0b1dcbf,7384f874f186f13f,5a42d58ee3ede93f,48723ff47ec9e83f,8fc3c364f696e73f'
    ],
    [   64,
        'real_transform_u',
        [ [ '0.5', -1, 2, 3, '1.5' ], [ '0.1', '0.1', '0.2', '0.2', '0.3' ], 3, 1 ],
        '4f9d428fd272fa3f,4f0d550b642108c0,d7edbfc5259ffc3f,a1c56503bad3f13f,bb0b352bbe8ede3f,34269d1b21c3c13f,09de7824e0b4c73f,919684bda8f3c83f,98b6afc44523ca3f,28a16479a37dce3f'
    ],
    [   64,
        'transform_axes',
        [ [ [ 1, 0 ], [ 2, 1 ], [ 3, -1 ], [ 4, 0 ], [ 5, 2 ], [ 6, 0 ] ], [ 2, 3 ], [ 1, 2 ], 0 ],
        '0000000000001c40,555555555555e53f,8b19c8a2d33c01c0,c2dd3af05124edbf,1099812c3acdc33f,ca21966bf23bcf3f,00000000000008c0,555555555555e5bf,555555555555c1bc,555555555555d53f,000000000000c0bc,555555555555d53f'
    ],
    [   64,
        'transform_axes',
        [   [ [ '0.5', -1 ], [ -2, '0.25' ], [ 1, 1 ], [ 0, 3 ], [ -1, -1 ], [ 2, '0.5' ] ],
            [ 3, 2 ],
            [ 2, 1 ], 1
        ],
        '3e2c0c70bd20ca3f,6b5e083d82f6f13f,3e2c0c70bd20ca3f,89740ef5e006ffbf,765fab4c94e404c0,a69b07667654f0bf,318eda8eb9b0f93f,54c18014b6e4f93f,400f8f9a7740e23f,a59b07667654f0bf,3dbf3af59108f43f,47b67db8865cf3bf'
    ],
    [   64,
        'transform_axes_u',
        [   [ [ 1,     0 ], [ 2, 1 ], [ 3, -1 ], [ 4, 0 ], [ 5, 2 ], [ 6, 0 ] ],
            [ [ '0.1', '0.2' ] ],
            [ 2, 3 ],
            [ 1, 2 ], 0
        ],
        '0000000000001c40,555555555555e53f,8b19c8a2d33c01c0,c2dd3af05124edbf,1099812c3acdc33f,ca21966bf23bcf3f,00000000000008c0,555555555555e5bf,555555555555c1bc,555555555555d53f,000000000000c0bc,555555555555d53f,501be8b4814e7b3f,501be8b4814e9b3f,0000000000000000,121111111111913f,121111111111913f,0000000000000000,121111111111913f,121111111111913f,0000000000000000,501be8b4814e7b3f,501be8b4814e9b3f,0000000000000000,121111111111913f,121111111111913f,0000000000000000,121111111111913f,121111111111913f,0000000000000000'
    ],
    [   64,
        'transform_axes_u',
        [   [ [ '0.5', -1 ], [ -2, '0.25' ], [ 1, 1 ], [ 0, 3 ], [ -1, -1 ], [ 2, '0.5' ] ],
            [ [ '0.1', '0.2' ] ],
            [ 3, 2 ],
            [ 2, 1 ], 1
        ],
        '3e2c0c70bd20ca3f,6b5e083d82f6f13f,3e2c0c70bd20ca3f,89740ef5e006ffbf,765fab4c94e404c0,a69b07667654f0bf,318eda8eb9b0f93f,54c18014b6e4f93f,400f8f9a7740e23f,a59b07667654f0bf,3dbf3af59108f43f,47b67db8865cf3bf,7914ae47e17a843f,7c14ae47e17aa43f,0000000000000000,7914ae47e17a843f,7c14ae47e17aa43f,0000000000000000,999999999999993f,9b9999999999993f,0000000000000000,999999999999993f,9b9999999999993f,0000000000000000,999999999999993f,9b9999999999993f,0000000000000000,999999999999993f,9b9999999999993f,0000000000000000'
    ],
    [   64,
        'fft_batch',
        [ [ [ 1, 0 ], [ 2, 1 ], [ 3, -1 ], [ 4, 0 ], [ 5, 2 ], [ 6, 0 ] ], [ 0, 2, 6 ], 0, 0 ],
        '0000000000000840,000000000000f03f,000000000000f0bf,000000000000f0bf,0000000000003240,000000000000f03f,00000000000000c0,000000000000f0bf,00000000000000c0,000000000000f03f,00000000000000c0,00000000000014c0'
    ],
    [   64,
        'fft_batch',
        [   [ [ '0.5', -1 ], [ -2, '0.25' ], [ 1, 1 ], [ 0, 3 ], [ -1, -1 ], [ 2, '0.5' ] ],
            [ 0, 3, 6 ],
            1, 1
        ],
        '1d339045a779d2bf,1d339045a779c23f,1b339045a779ee3f,c49442f46b8103c0,6dcc40169de6c93f,f5acf52e50fae13f,1d339045a779e23f,e43ff4161118f73f,e7cc6fba5886dd3f,384c2944bf16d83f,c80c64d1699ef0bf,882985e8d7020b40'
    ],
    [   64,
        'fft_batch_u',
        [   [ [ 1,     0 ], [ 2, 1 ], [ 3, -1 ], [ 4, 0 ], [ 5, 2 ], [ 6, 0 ] ],
            [ [ '0.1', '0.2' ] ],
            [ 0, 2, 6 ],
            0, 0
        ],
        '0000000000000840,000000000000f03f,000000000000f0bf,000000000000f0bf,0000000000003240,000000000000f03f,00000000000000c0,000000000000f0bf,00000000000000c0,000000000000f03f,00000000000000c0,00000000000014c0,7c14ae47e17a943f,7c14ae47e17ab43f,0000000000000000,7c14ae47e17a943f,7c14ae47e17ab43f,0000000000000000,7c14ae47e17aa43f,7c14ae47e17ac43f,0000000000000000,9b9999999999b93f,9b9999999999b93f,0000000000000000,7c14ae47e17aa43f,7c14ae47e17ac43f,0000000000000000,9b9999999999b93f,9b9999999999b93f,0000000000000000'
    ],
    [   64,
        'fft_batch_u',
        [   [ [ '0.5', -1 ], [ -2, '0.25' ], [ 1, 1 ], [ 0, 3 ], [ -1, -1 ], [ 2, '0.5' ] ],
            [ [ '0.1', '0.2' ] ],
            [ 0, 3, 6 ],
            1, 1
        ],
        '1d339045a779d2bf,1d339045a779c23f,1b339045a779ee3f,c49442f46b8103c0,6dcc40169de6c93f,f5acf52e50fae13f,1d339045a779e23f,e43ff4161118f73f,e7cc6fba5886dd3f,384c2944bf16d83f,c80c64d1699ef0bf,882985e8d7020b40,7c14ae47e17a843f,7e14ae47e17aa43f,0000000000000000,9d9999999999993f,9d9999999999993f,0000000000000000,9d9999999999993f,9d9999999999993f,0000000000000000,7c14ae47e17a843f,7e14ae47e17aa43f,0000000000000000,9d9999999999993f,9d9999999999993f,0000000000000000,9d9999999999993f,9d9999999999993f,0000000000000000'
    ],
    [ 64, 'fftn_scratch_len',           [ [ 2, 3 ], [ 0, 1 ] ], '12' ],
    [ 64, 'fftn_scratch_len',           [ [ 3, 5 ], [1] ],      '20' ],
    [ 64, 'real_scratch_len',           [ 4,        1 ],        '32' ],
    [ 64, 'real_scratch_len',           [ 9,        0 ],        '64' ],
    [ 64, 'transform_axes_scratch_len', [ [ 2, 3 ], [ 1, 3 ] ], '28' ],
    [ 64, 'transform_axes_scratch_len', [ [ 4, 5 ], [ 2, 0 ] ], '24' ],
    [ 64, 'fft_batch_scratch_len',      [ [ 0, 2, 6 ] ], '8' ],
    [ 64, 'fft_batch_scratch_len',      [ [ 0, 5, 7 ] ], '10' ],
    [   32, 'fftn',
        [   [ [ 1, 0 ], [ 2, 1 ], [ 3, -1 ], [ 4, 0 ], [ 5, 2 ], [ 6, 0 ] ],
            [ 2,        3 ],
            [ 0,        1 ],
            0, 0
        ],
        '0000a841,00000040,a09eed3e,b0673b3f,eed9cec0,ecd92ec0,000010c1,000000c0,00000035,0000803f,00001035,0000803f'
    ],
    [   32, 'fftn',
        [   [ [ '0.5', -1 ], [ -2, '0.25' ], [ 1, 1 ], [ 0, 3 ], [ -1, -1 ], [ 2, '0.5' ] ],
            [ 3, 2 ],
            [1], 1, 1
        ],
        'b6c387bf,b6c307bf,3046e23f,304662bf,f304353f,f3043540,f304353f,f304b5bf,f304353f,f304b5be,b6c307c0,b6c387bf'
    ],
    [   32, 'fftn_u',
        [   [ [ 1,     0 ], [ 2, 1 ], [ 3, -1 ], [ 4, 0 ], [ 5, 2 ], [ 6, 0 ] ],
            [ [ '0.1', '0.2' ] ],
            [ 2, 3 ],
            [ 0, 1 ],
            0, 0
        ],
        '0000a841,00000040,a09eed3e,b0673b3f,eed9cec0,ecd92ec0,000010c1,000000c0,00000035,0000803f,00001035,0000803f,90c2753d,90c2753e,00000000,9a99193e,9a99193e,00000000,9a99193e,9a99193e,00000000,90c2753d,90c2753e,00000000,9a99193e,9a99193e,00000000,9a99193e,9a99193e,00000000'
    ],
    [   32, 'fftn_u',
        [   [ [ '0.5', -1 ], [ -2, '0.25' ], [ 1, 1 ], [ 0, 3 ], [ -1, -1 ], [ 2, '0.5' ] ],
            [   [ '0.1', '0.2' ],
                [ '0.3', '0.1' ],
                [ '0.2', '0.2' ],
                [ '0.1', '0.1' ],
                [ '0.4', '0.2' ],
                [ '0.3', '0.3' ]
            ],
            [ 3, 2 ],
            [0],
            1, 2
        ],
        '0000003f,000080bf,00000000,00007040,d7b39dbf,ae673b3f,3348a5c0,ecd94ec0,ecd90e40,ecd92ec0,6abe55bf,a89e6d3e,3f0a573e,92c2f53d,00000000,5d8f423e,ae47e13d,00000000,92c2f53d,3f0a573e,9cd5543d,5d8f423e,ae47e13d,00000000,92c2f53d,3f0a573e,9cd554bd,5d8f423e,ae47e13d,00000000'
    ],
    [ 32, 'fftfreq',  [ '0.5', 5 ],      '00000000,cdcccc3e,cdcc4c3f,cdcc4cbf,cdccccbe' ],
    [ 32, 'fftfreq',  [ 2,     4 ],      '00000000,0000003e,000080be,000000be' ],
    [ 32, 'rfftfreq', [ 6,     1 ],      '00000000,abaa2a3e,abaaaa3e,0000003f' ],
    [ 32, 'rfftfreq', [ 5,     '0.25' ], '00000000,cdcc4c3f,cdcccc3f' ],
    [   32,
        'fftshift',
        [ [ [ 1, 0 ], [ 2, 1 ], [ 3, -1 ], [ 4, 0 ], [ 5, 2 ], [ 6, 0 ] ], [ 2, 3 ], [1] ],
        '00004040,000080bf,0000803f,00000000,00000040,0000803f,0000c040,00000000,00008040,00000000,0000a040,00000040'
    ],
    [   32,
        'fftshift',
        [   [ [ '0.5', -1 ], [ -2, '0.25' ], [ 1, 1 ], [ 0, 3 ], [ -1, -1 ], [ 2, '0.5' ] ],
            [ 3, 2 ],
            [ 0, 1 ]
        ],
        '00000040,0000003f,000080bf,000080bf,000000c0,0000803e,0000003f,000080bf,00000000,00004040,0000803f,0000803f'
    ],
    [   32,
        'ifftshift',
        [ [ [ 1, 0 ], [ 2, 1 ], [ 3, -1 ], [ 4, 0 ], [ 5, 2 ], [ 6, 0 ] ], [ 2, 3 ], [1] ],
        '00000040,0000803f,00004040,000080bf,0000803f,00000000,0000a040,00000040,0000c040,00000000,00008040,00000000'
    ],
    [   32,
        'ifftshift',
        [   [ [ '0.5', -1 ], [ -2, '0.25' ], [ 1, 1 ], [ 0, 3 ], [ -1, -1 ], [ 2, '0.5' ] ],
            [ 3, 2 ],
            [ 0, 1 ]
        ],
        '00000000,00004040,0000803f,0000803f,00000040,0000003f,000080bf,000080bf,000000c0,0000803e,0000003f,000080bf'
    ],
    [ 32, 'real_transform', [ [ 1, 2, 3, 4 ], 1, 0 ], '0000a041,6ae0c9c0,00000000,f48ce5be' ],
    [   32,                                   'real_transform',
        [ [ '0.5', -1, 2, 3, '1.5' ], 5, 1 ], 'c7762b40,b0c631c0,d7e2183e,8daf623f,2ef9643f'
    ],
    [   32,                       'inverse_real_transform',
        [ [ 1, 2, 3, 4 ], 1, 0 ], '78febf3f,a8a591bf,c487a73e,08d641be'
    ],
    [   32,                                   'inverse_real_transform',
        [ [ '0.5', -1, 2, 3, '1.5' ], 6, 2 ], 'de8d0741,5c8b0cc1,f0bbf13e,f8353340,00008040'
    ],
    [   32, 'real_transform_u',
        [ [ 1, 2, 3, 4 ], [ '0.1', '0.2', '0.3', '0.4' ], 1, 0 ],
        '0000a041,6ae0c9c0,00000000,f48ce5be,8c378c3f,1d6f4f3f,f84b463f,b3b73c3f'
    ],
    [   32,
        'real_transform_u',
        [ [ '0.5', -1, 2, 3, '1.5' ], [ '0.1', '0.1', '0.2', '0.2', '0.3' ], 3, 1 ],
        '9496d33f,200b41c0,30f9e43f,ce9d8e3f,f275f43e,09190e3e,02a73d3e,469d473e,2e1a513e,1bed733e'
    ],
    [   32,
        'transform_axes',
        [ [ [ 1, 0 ], [ 2, 1 ], [ 3, -1 ], [ 4, 0 ], [ 5, 2 ], [ 6, 0 ] ], [ 2, 3 ], [ 1, 2 ], 0 ],
        '0000e040,abaa2a3f,9fe609c0,902269bf,c0691e3e,96df793e,000040c0,abaa2abf,00004034,abaaaa3e,abaa2a34,abaaaa3e'
    ],
    [   32,
        'transform_axes',
        [   [ [ '0.5', -1 ], [ -2, '0.25' ], [ 1, 1 ], [ 0, 3 ], [ -1, -1 ], [ 2, '0.5' ] ],
            [ 3, 2 ],
            [ 2, 1 ], 1
        ],
        'eb05513e,11b48f3f,eb05513e,0637f8bf,a22427c0,b3a382bf,cb85cd3f,b025cf3f,bc03123f,b4a382bf,9144a03f,35e49abf'
    ],
    [   32,
        'transform_axes_u',
        [   [ [ 1,     0 ], [ 2, 1 ], [ 3, -1 ], [ 4, 0 ], [ 5, 2 ], [ 6, 0 ] ],
            [ [ '0.1', '0.2' ] ],
            [ 2, 3 ],
            [ 1, 2 ], 0
        ],
        '0000e040,abaa2a3f,9fe609c0,902269bf,c0691e3e,96df793e,000040c0,abaa2abf,00004034,abaaaa3e,abaa2a34,abaaaa3e,1274da3b,1074da3c,00000000,8a88883c,8a88883c,00000000,8a88883c,8a88883c,00000000,1274da3b,1074da3c,00000000,8a88883c,8a88883c,00000000,8a88883c,8a88883c,00000000'
    ],
    [   32,
        'transform_axes_u',
        [   [ [ '0.5', -1 ], [ -2, '0.25' ], [ 1, 1 ], [ 0, 3 ], [ -1, -1 ], [ 2, '0.5' ] ],
            [ [ '0.1', '0.2' ] ],
            [ 3, 2 ],
            [ 2, 1 ], 1
        ],
        'eb05513e,11b48f3f,eb05513e,0637f8bf,a22427c0,b3a382bf,cb85cd3f,b025cf3f,bc03123f,b4a382bf,9144a03f,35e49abf,0cd7233c,0ad7233d,00000000,0cd7233c,0ad7233d,00000000,cdcccc3c,cdcccc3c,00000000,cdcccc3c,cdcccc3c,00000000,cdcccc3c,cdcccc3c,00000000,cdcccc3c,cdcccc3c,00000000'
    ],
    [   32,
        'fft_batch',
        [ [ [ 1, 0 ], [ 2, 1 ], [ 3, -1 ], [ 4, 0 ], [ 5, 2 ], [ 6, 0 ] ], [ 0, 2, 6 ], 0, 0 ],
        '00004040,0000803f,000080bf,000080bf,00009041,0000803f,000000c0,000080bf,000000c0,0000803f,000000c0,0000a0c0'
    ],
    [   32,
        'fft_batch',
        [   [ [ '0.5', -1 ], [ -2, '0.25' ], [ 1, 1 ], [ 0, 3 ], [ -1, -1 ], [ 2, '0.5' ] ],
            [ 0, 3, 6 ],
            1, 1
        ],
        '3acd93be,3acd133e,3acd733f,600b1cc0,ec344f3e,80d20f3f,3acd133f,88c0b83f,c532ec3e,fab5c03e,4ff384bf,bf165840'
    ],
    [   32,
        'fft_batch_u',
        [   [ [ 1,     0 ], [ 2, 1 ], [ 3, -1 ], [ 4, 0 ], [ 5, 2 ], [ 6, 0 ] ],
            [ [ '0.1', '0.2' ] ],
            [ 0, 2, 6 ],
            0, 0
        ],
        '00004040,0000803f,000080bf,000080bf,00009041,0000803f,000000c0,000080bf,000000c0,0000803f,000000c0,0000a0c0,0cd7a33c,0bd7a33d,00000000,0cd7a33c,0bd7a33d,00000000,0cd7233d,0bd7233e,00000000,cecccc3d,cecccc3d,00000000,0cd7233d,0bd7233e,00000000,cecccc3d,cecccc3d,00000000'
    ],
    [   32,
        'fft_batch_u',
        [   [ [ '0.5', -1 ], [ -2, '0.25' ], [ 1, 1 ], [ 0, 3 ], [ -1, -1 ], [ 2, '0.5' ] ],
            [ [ '0.1', '0.2' ] ],
            [ 0, 3, 6 ],
            1, 1
        ],
        '3acd93be,3acd133e,3acd733f,600b1cc0,ec344f3e,80d20f3f,3acd133f,88c0b83f,c532ec3e,fab5c03e,4ff384bf,bf165840,0ad7233c,0ad7233d,00000000,cdcccc3c,cdcccc3c,00000000,cdcccc3c,cdcccc3c,00000000,0ad7233c,0ad7233d,00000000,cdcccc3c,cdcccc3c,00000000,cdcccc3c,cdcccc3c,00000000'
    ],
    [ 32, 'fftn_scratch_len',           [ [ 2, 3 ], [ 0, 1 ] ], '12' ],
    [ 32, 'fftn_scratch_len',           [ [ 3, 5 ], [1] ],      '20' ],
    [ 32, 'real_scratch_len',           [ 4,        1 ],        '32' ],
    [ 32, 'real_scratch_len',           [ 9,        0 ],        '64' ],
    [ 32, 'transform_axes_scratch_len', [ [ 2, 3 ], [ 1, 3 ] ], '28' ],
    [ 32, 'transform_axes_scratch_len', [ [ 4, 5 ], [ 2, 0 ] ], '24' ],
    [ 32, 'fft_batch_scratch_len',      [ [ 0, 2, 6 ] ], '8' ],
    [ 32, 'fft_batch_scratch_len',      [ [ 0, 5, 7 ] ], '10' ],
);

sub flat {
    my ($value) = @_;
    return map { flat($_) } @{$value} if ref $value eq 'ARRAY';
    return $value;
}

sub bits_of {
    my ( $bits, $name, @value ) = @_;
    return join q{,}, @value if $name =~ /len/xms and $name !~ /freq/xms;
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
    [   'axes', sub { fftn( [ [ 1, 0 ], [ 2, 0 ], [ 3, 0 ], [ 4, 0 ] ], [ 2, 2 ], [2], 0, 0 ) },
        'InvalidInput', 1, 'invalid_input', 'axes', 'an axis is not in the shape'
    ],
    [   'axes length',
        sub { fftn( [ [ 1, 0 ], [ 2, 0 ], [ 3, 0 ], [ 4, 0 ] ], [ 3, 3 ], [0], 0, 0 ) },
        'Length', 2, 'length', 'x', 'length 4, expected 9'
    ],
    [   'cosine', sub { real_transform( [ 1, 2, 3, 4 ], 1, 9 ) },
        'InvalidInput', 1, 'invalid_input', 'norm',
        'must be 0 (backward), 1 (ortho) or 2 (forward)'
    ],
    [   'mixed',
        sub {
            transform_axes( [ [ 1, 0 ], [ 2, 0 ], [ 3, 0 ], [ 4, 0 ] ], [ 2, 2 ], [ 1, 2, 0 ], 0 );
        },
        'Length',
        2,
        'length',
        'kinds',
        'length 3, expected 2'
    ],
    [   'mixed batch',
        sub { fft_batch( [ [ 1, 0 ], [ 2, 0 ], [ 3, 0 ], [ 4, 0 ] ], [ 0, 9 ], 0, 0 ) },
        'InvalidInput',
        1,
        'invalid_input',
        'offsets',
        'the last offset must be the length of x'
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
}

# Every name of @EXPORT_OK has POD.
my $pm = $INC{'Math/RiceMath/SpectralCore.pm'};
open my $fh, '<', $pm or croak "open: $!";
my $text = do { local $/ = undef; <$fh> };
close $fh or croak "close: $!";
for my $name (@Math::RiceMath::SpectralCore::EXPORT_OK) {
    like( $text, qr/^=head2\s+\Q$name\E\s*$/xms, "$name has POD" );
}

done_testing;

1;
