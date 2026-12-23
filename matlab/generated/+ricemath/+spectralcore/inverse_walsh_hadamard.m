function out = inverse_walsh_hadamard(x, order, norm)
% RICEMATH.SPECTRALCORE.INVERSE_WALSH_HADAMARD  Inverse Walsh-Hadamard transform of a real vector.
%
%   out = ricemath.spectralcore.inverse_walsh_hadamard(x, order, norm)
%
%   Inputs (real vectors; a complex vector may be complex; the C library does the work):
%     x: samples: a vector (complex or real as the function needs; an empty vector is allowed)
%     order: code of the Walsh-Hadamard order
%     norm: 0 backward, 1 ortho, 2 forward
%
%   Output: out: column vector (complex when the result is complex).
%
%   Errors: ricemath:spectralcore:<kind name> (invalid_input, length, overflow,
%   null_pointer, internal) with the argument name and the reason of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_spectralcore_call('inverse_walsh_hadamard', 'out:r', 'Rii', x, order, norm);
end
