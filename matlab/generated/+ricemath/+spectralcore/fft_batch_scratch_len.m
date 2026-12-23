function out = fft_batch_scratch_len(offsets)
% RICEMATH.SPECTRALCORE.FFT_BATCH_SCRATCH_LEN  Number of complex scratch items that fft_batch needs.
%
%   out = ricemath.spectralcore.fft_batch_scratch_len(offsets)
%
%   Inputs (real vectors; a complex vector may be complex; the C library does the work):
%     offsets: vector of row starts, one more than the number of rows (zero based)
%
%   Output: out: column vector (complex when the result is complex).
%
%   Errors: ricemath:spectralcore:<kind name> (invalid_input, length, overflow,
%   null_pointer, internal) with the argument name and the reason of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_spectralcore_call('fft_batch_scratch_len', 'value:n', 'Z', offsets);
end
