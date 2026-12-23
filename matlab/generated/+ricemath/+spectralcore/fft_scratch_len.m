function out = fft_scratch_len(n)
% RICEMATH.SPECTRALCORE.FFT_SCRATCH_LEN  Number of complex scratch items that fft needs for a length.
%
%   out = ricemath.spectralcore.fft_scratch_len(n)
%
%   Inputs (real arrays; a scalar is broadcast; a single input gives a single result):
%     n: transform length (count)
%
%   Output: out: number of scratch items (count), with the shape of the input.
%
%   Errors: ricemath:spectralcore:<kind name> (invalid_input, length, overflow,
%   null_pointer, internal) with the argument name and the reason of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_spectralcore_call('fft_scratch_len', {}, 'r', n);
end
