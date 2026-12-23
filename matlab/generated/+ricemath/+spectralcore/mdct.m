function out = mdct(x, window)
% RICEMATH.SPECTRALCORE.MDCT  Modified discrete cosine transform of a block of 2N samples.
%
%   out = ricemath.spectralcore.mdct(x, window)
%
%   Inputs (real vectors; a complex vector may be complex; the C library does the work):
%     x: samples: a vector (complex or real as the function needs; an empty vector is allowed)
%     window: window of 2N weights (a vector as long as the 2N-sample block)
%
%   Output: out: column vector (complex when the result is complex).
%
%   Errors: ricemath:spectralcore:<kind name> (invalid_input, length, overflow,
%   null_pointer, internal) with the argument name and the reason of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_spectralcore_call('mdct', 'out:r', 'RR', x, window);
end
