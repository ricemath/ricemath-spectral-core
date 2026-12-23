% Example of ricemath.spectralcore: four calls and one error. Copyright (c) 2026 Kevin J. Rice
x = [1; 2; 3; 4];
spectrum = ricemath.spectralcore.fft(x, 0, 0);
fprintf('fft real: ');
fprintf('%.12g ', real(spectrum));
fprintf('\nfft imag: ');
fprintf('%.12g ', imag(spectrum));
fprintf('\nnext_fast_len(13): %.12g\n', ricemath.spectralcore.next_fast_len(13));
fprintf('fftfreq: ');
fprintf('%.12g ', ricemath.spectralcore.fftfreq(0.5, 4));
variance = struct('re', 0.01, 'im', 0.04, 'covariance', 0.005);
p = ricemath.spectralcore.polar(3 + 4i, variance);
fprintf('\npolar amplitude: %.12g, phase: %.12g\n', p.amplitude, p.phase);
[result, err] = ricemath_spectralcore_call('fft', 'out:c', 'Cii', x, 0, 9);
fprintf('error: status %d, %s, argument %s\n', err.status, err.kind_name, err.argument);
fprintf('result is empty: %d\n', isempty(result));
