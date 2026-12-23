function out = next_fast_len(n)
% RICEMATH.SPECTRALCORE.NEXT_FAST_LEN  Smallest length not below n that the library transforms fast.
%
%   out = ricemath.spectralcore.next_fast_len(n)
%
%   Inputs (real arrays; a scalar is broadcast; a single input gives a single result):
%     n: length (count)
%
%   Output: out: the length (count), with the shape of the input.
%
%   Errors: ricemath:spectralcore:<kind name> (invalid_input, length, overflow,
%   null_pointer, internal) with the argument name and the reason of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_spectralcore_call('next_fast_len', {}, 'r', n);
end
