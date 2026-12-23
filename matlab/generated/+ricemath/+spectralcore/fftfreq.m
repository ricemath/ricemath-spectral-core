function out = fftfreq(spacing, out_len)
% RICEMATH.SPECTRALCORE.FFTFREQ  Frequencies of the bins of a Fourier transform.
%
%   out = ricemath.spectralcore.fftfreq(spacing, out_len)
%
%   Inputs (real vectors; a complex vector may be complex; the C library does the work):
%     spacing: sample spacing
%     out_len: number of items of the result (count)
%
%   Output: out: column vector (complex when the result is complex).
%
%   Errors: ricemath:spectralcore:<kind name> (invalid_input, length, overflow,
%   null_pointer, internal) with the argument name and the reason of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_spectralcore_call('fftfreq', 'out:r', 'dz', spacing, out_len);
end
