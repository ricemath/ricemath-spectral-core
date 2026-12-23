function out = dft_direct_u(x, std_dev, direction, norm)
% RICEMATH.SPECTRALCORE.DFT_DIRECT_U  Direct discrete Fourier transform with standard uncertainties.
%
%   out = ricemath.spectralcore.dft_direct_u(x, std_dev, direction, norm)
%
%   Inputs (real vectors; a complex vector may be complex; the C library does the work):
%     x: samples: a vector (complex or real as the function needs; an empty vector is allowed)
%     std_dev: standard uncertainty: one value, or one for each sample (a complex value gives the real and the imaginary part)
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
out = ricemath_spectralcore_call('dft_direct_u', 'out:c,variance:v', 'CCii', x, std_dev, direction, norm);
end
