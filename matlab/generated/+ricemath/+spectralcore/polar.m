function out = polar(value, variance)
% RICEMATH.SPECTRALCORE.POLAR  Amplitude and phase of a complex value, with their standard deviations.
%
%   out = ricemath.spectralcore.polar(value, variance)
%
%   Inputs (real arrays; a scalar is broadcast; a single input gives a single result):
%     value: complex value (any unit)
%     variance: struct with fields re, im, covariance: the variances of the real and imaginary part and their covariance (unit squared)
%
%   Output: out: struct with the C field names, each with the shape of the input:
%     amplitude: amplitude (unit of value)
%     amplitude_std_dev: standard deviation of the amplitude (unit of value)
%     phase: phase (radian)
%     phase_std_dev: standard deviation of the phase (radian)
%
%   Errors: ricemath:spectralcore:<kind name> (invalid_input, length, overflow,
%   null_pointer, internal) with the argument name and the reason of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_spectralcore_call('polar', {'amplitude', 'amplitude_std_dev', 'phase', 'phase_std_dev'}, 'cv', value, variance);
end
