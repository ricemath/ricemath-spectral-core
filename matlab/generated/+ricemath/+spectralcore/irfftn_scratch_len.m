function out = irfftn_scratch_len(shape, axes)
% RICEMATH.SPECTRALCORE.IRFFTN_SCRATCH_LEN  Number of complex scratch items that irfftn needs.
%
%   out = ricemath.spectralcore.irfftn_scratch_len(shape, axes)
%
%   Inputs (real vectors; a complex vector may be complex; the C library does the work):
%     shape: vector of the lengths of the axes (C order)
%     axes: vector of the axes to transform (zero based, as in the C library)
%
%   Output: out: column vector (complex when the result is complex).
%
%   Errors: ricemath:spectralcore:<kind name> (invalid_input, length, overflow,
%   null_pointer, internal) with the argument name and the reason of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_spectralcore_call('irfftn_scratch_len', 'value:n', 'ZZ', shape, axes);
end
