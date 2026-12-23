function out = hartley_u(x, std_dev, norm)
% RICEMATH.SPECTRALCORE.HARTLEY_U  Hartley transform with standard uncertainties.
%
%   out = ricemath.spectralcore.hartley_u(x, std_dev, norm)
%
%   Inputs (real vectors; a complex vector may be complex; the C library does the work):
%     x: samples: a vector (complex or real as the function needs; an empty vector is allowed)
%     std_dev: standard uncertainty: one value, or one for each sample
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
out = ricemath_spectralcore_call('hartley_u', 'out:r,out_std_dev:r', 'RRi', x, std_dev, norm);
end
