function out = irfft_u(x, std_dev, norm, out_len)
% RICEMATH.SPECTRALCORE.IRFFT_U  Inverse real Fourier transform with standard uncertainties.
%
%   out = ricemath.spectralcore.irfft_u(x, std_dev, norm, out_len)
%
%   Inputs (real vectors; a complex vector may be complex; the C library does the work):
%     x: samples: a vector (complex or real as the function needs; an empty vector is allowed)
%     std_dev: standard uncertainty: one value, or one for each sample (a complex value gives the real and the imaginary part)
%     norm: 0 backward, 1 ortho, 2 forward
%     out_len: number of items of the result (count)
%
%   Output: out: struct with the C names of the results:
%     out: column vector, or struct re, im, covariance
%     out_std_dev: column vector, or struct re, im, covariance
%
%   Errors: ricemath:spectralcore:<kind name> (invalid_input, length, overflow,
%   null_pointer, internal) with the argument name and the reason of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_spectralcore_call('irfft_u', 'out:r,out_std_dev:r', 'CCiz', x, std_dev, norm, out_len);
end
