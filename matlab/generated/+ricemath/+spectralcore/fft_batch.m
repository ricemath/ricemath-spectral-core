function out = fft_batch(x, offsets, direction, norm)
% RICEMATH.SPECTRALCORE.FFT_BATCH  Fourier transform of rows of unequal length.
%
%   out = ricemath.spectralcore.fft_batch(x, offsets, direction, norm)
%
%   Inputs (real vectors; a complex vector may be complex; the C library does the work):
%     x: samples: a vector (complex or real as the function needs; an empty vector is allowed)
%     offsets: vector of row starts, one more than the number of rows (zero based)
%     direction: 0 forward, 1 inverse
%     norm: 0 backward, 1 ortho, 2 forward
%
%   Output: out: column vector (complex when the result is complex).
%
%   Errors: ricemath:spectralcore:<kind name> (invalid_input, length, overflow,
%   null_pointer, internal) with the argument name and the reason of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_spectralcore_call('fft_batch', 'out:c', 'CZii', x, offsets, direction, norm);
end
