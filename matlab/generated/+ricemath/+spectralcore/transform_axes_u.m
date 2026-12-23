function out = transform_axes_u(x, std_dev, shape, kinds, norm)
% RICEMATH.SPECTRALCORE.TRANSFORM_AXES_U  Transform each axis with its own kind, with standard uncertainties.
%
%   out = ricemath.spectralcore.transform_axes_u(x, std_dev, shape, kinds, norm)
%
%   Inputs (real vectors; a complex vector may be complex; the C library does the work):
%     x: samples: a vector (complex or real as the function needs; an empty vector is allowed)
%     std_dev: standard uncertainty: one value, or one for each sample (a complex value gives the real and the imaginary part)
%     shape: vector of the lengths of the axes (C order)
%     kinds: vector with one code for each axis: 0 none, 1 forward, 2 inverse, 3 real
%     norm: 0 backward, 1 ortho, 2 forward
%
%   Output: out: struct with the C names of the results:
%     out: column vector, or struct re, im, covariance
%     variance: column vector, or struct re, im, covariance
%
%   Errors: ricemath:spectralcore:<kind name> (invalid_input, length, overflow,
%   null_pointer, internal) with the argument name and the reason of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_spectralcore_call('transform_axes_u', 'out:c,variance:v', 'CCZIi', x, std_dev, shape, kinds, norm);
end
