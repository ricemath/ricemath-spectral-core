function out = irfft(x, norm, out_len)
% RICEMATH.SPECTRALCORE.IRFFT  Inverse Fourier transform of a half spectrum to a real vector.
%
%   out = ricemath.spectralcore.irfft(x, norm, out_len)
%
%   Inputs (real vectors; a complex vector may be complex; the C library does the work):
%     x: samples: a vector (complex or real as the function needs; an empty vector is allowed)
%     norm: 0 backward, 1 ortho, 2 forward
%     out_len: number of items of the result (count)
%
%   Output: out: column vector (complex when the result is complex).
%
%   Errors: ricemath:spectralcore:<kind name> (invalid_input, length, overflow,
%   null_pointer, internal) with the argument name and the reason of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_spectralcore_call('irfft', 'out:r', 'Ciz', x, norm, out_len);
end
