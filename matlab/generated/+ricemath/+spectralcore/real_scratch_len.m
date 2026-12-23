function out = real_scratch_len(n, kind)
% RICEMATH.SPECTRALCORE.REAL_SCRATCH_LEN  Number of complex scratch items that a real transform needs.
%
%   out = ricemath.spectralcore.real_scratch_len(n, kind)
%
%   Inputs (real arrays; a scalar is broadcast; a single input gives a single result):
%     n: transform length (count)
%     kind: kind code 0 to 15: DCT 1 to 4, DST 1 to 4, DCT 5 to 8 (8 to 11), DST 5 to 8 (12 to 15)
%
%   Output: out: number of scratch items (count), with the shape of the input.
%
%   Errors: ricemath:spectralcore:<kind name> (invalid_input, length, overflow,
%   null_pointer, internal) with the argument name and the reason of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_spectralcore_call('real_scratch_len', {}, 'rr', n, kind);
end
