function out = rfftfreq(n, spacing)
% RICEMATH.SPECTRALCORE.RFFTFREQ  Frequencies of the bins of a real Fourier transform.
%
%   out = ricemath.spectralcore.rfftfreq(n, spacing)
%
%   Inputs (real vectors; a complex vector may be complex; the C library does the work):
%     n: transform length (count)
%     spacing: sample spacing
%
%   Output: out: column vector (complex when the result is complex).
%
%   Errors: ricemath:spectralcore:<kind name> (invalid_input, length, overflow,
%   null_pointer, internal) with the argument name and the reason of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_spectralcore_call('rfftfreq', 'out:r', 'zd', n, spacing);
end
