function out = transform_axes(x, shape, kinds, norm)
% RICEMATH.SPECTRALCORE.TRANSFORM_AXES  Transform each axis of a complex array with its own kind.
%
%   out = ricemath.spectralcore.transform_axes(x, shape, kinds, norm)
%
%   Inputs (real vectors; a complex vector may be complex; the C library does the work):
%     x: samples: a vector (complex or real as the function needs; an empty vector is allowed)
%     shape: vector of the lengths of the axes (C order)
%     kinds: vector with one code for each axis: 0 none, 1 forward, 2 inverse, 3 real
%     norm: 0 backward, 1 ortho, 2 forward
%
%   Output: out: column vector (complex when the result is complex).
%
%   Errors: ricemath:spectralcore:<kind name> (invalid_input, length, overflow,
%   null_pointer, internal) with the argument name and the reason of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_spectralcore_call('transform_axes', 'out:c', 'CZIi', x, shape, kinds, norm);
end
