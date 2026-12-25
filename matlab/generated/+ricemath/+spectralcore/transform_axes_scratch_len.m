function out = transform_axes_scratch_len(shape, kinds)
% RICEMATH.SPECTRALCORE.TRANSFORM_AXES_SCRATCH_LEN  Number of complex scratch items that transform_axes needs.
%
%   out = ricemath.spectralcore.transform_axes_scratch_len(shape, kinds)
%
%   Inputs (real vectors; a complex vector may be complex; the C library does the work):
%     shape: vector of the lengths of the axes (C order)
%     kinds: vector with one code for each axis: 0 none, 1 forward, 2 inverse, 3 real
%
%   Output: out: column vector (complex when the result is complex).
%
%   Errors: ricemath:spectralcore:<kind name> (invalid_input, length, overflow,
%   null_pointer, internal) with the argument name and the reason of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_spectralcore_call('transform_axes_scratch_len', 'value:n', 'ZI', shape, kinds);
end
