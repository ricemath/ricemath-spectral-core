function out = fftn(x, shape, axes, direction, norm)
% RICEMATH.SPECTRALCORE.FFTN  Fourier transform over some axes of a complex array.
%
%   out = ricemath.spectralcore.fftn(x, shape, axes, direction, norm)
%
%   Inputs (real vectors; a complex vector may be complex; the C library does the work):
%     x: samples: a vector (complex or real as the function needs; an empty vector is allowed)
%     shape: vector of the lengths of the axes (C order)
%     axes: vector of the axes to transform (zero based, as in the C library)
%     direction: 0 forward, 1 inverse
%     norm: 0 backward, 1 ortho, 2 forward
%
%   Output: out: column vector (complex when the result is complex).
%
%   Errors: ricemath:spectralcore:<kind name> (invalid_input, length, overflow,
%   null_pointer, internal) with the argument name and the reason of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_spectralcore_call('fftn', 'out:c', 'CZZii', x, shape, axes, direction, norm);
end
