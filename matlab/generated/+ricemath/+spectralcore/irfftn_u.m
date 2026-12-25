function out = irfftn_u(x, std_dev, shape, axes, norm)
% RICEMATH.SPECTRALCORE.IRFFTN_U  Inverse real array transform with standard uncertainties.
%
%   out = ricemath.spectralcore.irfftn_u(x, std_dev, shape, axes, norm)
%
%   Inputs (real vectors; a complex vector may be complex; the C library does the work):
%     x: samples: a vector (complex or real as the function needs; an empty vector is allowed)
%     std_dev: standard uncertainty: one value, or one for each sample
%     shape: vector of the lengths of the axes (C order)
%     axes: vector of the axes to transform (zero based, as in the C library)
%     norm: 0 backward, 1 ortho, 2 forward
%
%   Output: out: struct with the C names of the results:
%     out: column vector, or struct re, im, covariance
%     out_std_dev: column vector, or struct re, im, covariance
%
%   Errors: ricemath:spectralcore:<kind name> (invalid_input, length, overflow,
%   null_pointer, internal) with the argument name and the reason of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_spectralcore_call('irfftn_u', 'out:r,out_std_dev:r', 'CCZZi', x, std_dev, shape, axes, norm);
end
