function out = rfft(x, norm)
% RICEMATH.SPECTRALCORE.RFFT  Fourier transform of a real vector, the half spectrum.
%
%   out = ricemath.spectralcore.rfft(x, norm)
%
%   Inputs (real vectors; a complex vector may be complex; the C library does the work):
%     x: samples: a vector (complex or real as the function needs; an empty vector is allowed)
%     norm: 0 backward, 1 ortho, 2 forward
%
%   Output: out: column vector (complex when the result is complex).
%
%   Errors: ricemath:spectralcore:<kind name> (invalid_input, length, overflow,
%   null_pointer, internal) with the argument name and the reason of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_spectralcore_call('rfft', 'out:c', 'Ri', x, norm);
end
