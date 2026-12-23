function out = real_transform_u(x, std_dev, kind, norm)
% RICEMATH.SPECTRALCORE.REAL_TRANSFORM_U  Cosine or sine transform with standard uncertainties.
%
%   out = ricemath.spectralcore.real_transform_u(x, std_dev, kind, norm)
%
%   Inputs (real vectors; a complex vector may be complex; the C library does the work):
%     x: samples: a vector (complex or real as the function needs; an empty vector is allowed)
%     std_dev: standard uncertainty: one value, or one for each sample (a complex value gives the real and the imaginary part)
%     kind: code of the real transform 0 to 7: DCT 1 to 4, DST 1 to 4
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
out = ricemath_spectralcore_call('real_transform_u', 'out:r,out_std_dev:r', 'RRii', x, std_dev, kind, norm);
end
