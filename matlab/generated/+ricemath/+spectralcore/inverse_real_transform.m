function out = inverse_real_transform(x, kind, norm)
% RICEMATH.SPECTRALCORE.INVERSE_REAL_TRANSFORM  Inverse cosine or sine transform of a real vector.
%
%   out = ricemath.spectralcore.inverse_real_transform(x, kind, norm)
%
%   Inputs (real vectors; a complex vector may be complex; the C library does the work):
%     x: samples: a vector (complex or real as the function needs; an empty vector is allowed)
%     kind: code of the real transform 0 to 15: DCT 1 to 4, DST 1 to 4, DCT 5 to 8 (8 to 11), DST 5 to 8 (12 to 15)
%     norm: 0 backward, 1 ortho, 2 forward
%
%   Output: out: column vector (complex when the result is complex).
%
%   Errors: ricemath:spectralcore:<kind name> (invalid_input, length, overflow,
%   null_pointer, internal) with the argument name and the reason of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_spectralcore_call('inverse_real_transform', 'out:r', 'Rii', x, kind, norm);
end
