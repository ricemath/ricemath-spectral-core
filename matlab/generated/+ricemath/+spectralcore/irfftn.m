function out = irfftn(x, shape, axes, norm)
% RICEMATH.SPECTRALCORE.IRFFTN  Inverse Fourier transform of a half spectrum to a real array.
%
%   out = ricemath.spectralcore.irfftn(x, shape, axes, norm)
%
%   Inputs (real vectors; a complex vector may be complex; the C library does the work):
%     x: samples: a vector (complex or real as the function needs; an empty vector is allowed)
%     shape: vector of the lengths of the axes (C order)
%     axes: vector of the axes to transform (zero based, as in the C library)
%     norm: 0 backward, 1 ortho, 2 forward
%
%   Output: out: column vector (complex when the result is complex).
%
%   Errors: ricemath:spectralcore:<kind name> (invalid_input, length, overflow,
%   null_pointer, internal) with the argument name and the reason of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_spectralcore_call('irfftn', 'out:r', 'CZZi', x, shape, axes, norm);
end
