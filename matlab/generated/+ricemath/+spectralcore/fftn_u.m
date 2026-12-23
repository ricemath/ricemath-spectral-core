function out = fftn_u(x, std_dev, shape, axes, direction, norm)
% RICEMATH.SPECTRALCORE.FFTN_U  Fourier transform over some axes, with standard uncertainties.
%
%   out = ricemath.spectralcore.fftn_u(x, std_dev, shape, axes, direction, norm)
%
%   Inputs (real vectors; a complex vector may be complex; the C library does the work):
%     x: samples: a vector (complex or real as the function needs; an empty vector is allowed)
%     std_dev: standard uncertainty: one value, or one for each sample (a complex value gives the real and the imaginary part)
%     shape: vector of the lengths of the axes (C order)
%     axes: vector of the axes to transform (zero based, as in the C library)
%     direction: 0 forward, 1 inverse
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
out = ricemath_spectralcore_call('fftn_u', 'out:c,variance:v', 'CCZZii', x, std_dev, shape, axes, direction, norm);
end
