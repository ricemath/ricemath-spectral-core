function test_part1()
    % TEST_PART1  Tests of part 1: gateway, wrappers and error identifiers.
    %
    %   Run through run_tests(). Expected bits come from one run of the Rust core through the C
    %   library: polar of 3+4i with variances 0.01, 0.04 and covariance 0.005.
    %
    % Copyright (c) 2026 Kevin J. Rice
    % The %! blocks below hold the tests.
end

%!function root = repo_root()
%!  root = fileparts(fileparts(fileparts(which('run_tests'))));
%!endfunction

%!test
%! % Module uncertainty: polar, bits of the Rust core.
%! v = struct('re', 0.01, 'im', 0.04, 'covariance', 0.005);
%! r = ricemath.spectralcore.polar(3 + 4i, v);
%! assert(dec2hex(typecast(r.amplitude, 'uint64')), '4014000000000000');
%! assert(dec2hex(typecast(r.amplitude_std_dev, 'uint64')), '3FC79A1EE347E9BB');
%! assert(dec2hex(typecast(r.phase, 'uint64')), '3FEDAC670561BB4F');
%! assert(dec2hex(typecast(r.phase_std_dev, 'uint64')), '3F99E7C6E43390B6');

%!test
%! % Module fourier: scratch length; module mixed: real scratch length.
%! assert(ricemath.spectralcore.fft_scratch_len(12), 24);
%! assert(ricemath.spectralcore.real_scratch_len(8, 1), 64);

%!test
%! % Module sizes: next fast length (value from the Rust core).
%! assert(ricemath.spectralcore.next_fast_len(13), 15);

%!test
%! % A single input calls the _f32 export and gives single (bits of the Rust core).
%! v = struct('re', 0.01, 'im', 0.04, 'covariance', 0.005);
%! r = ricemath.spectralcore.polar(single(3 + 4i), v);
%! assert(class(r.phase), 'single');
%! assert(dec2hex(typecast(r.phase, 'uint32')), '3F6D6338');

%!test
%! % Broadcast keeps the input shape.
%! r = ricemath.spectralcore.next_fast_len([1 2 3; 4 5 6]);
%! assert(size(r), [2 3]);
%! assert(r(2, 3), ricemath.spectralcore.next_fast_len(6));
%! p = ricemath.spectralcore.polar(ones(2, 3, 2), struct('re', 0, 'im', 0, 'covariance', 0));
%! assert(size(p.amplitude), [2 3 2]);

%!test
%! try
%!   ricemath.spectralcore.next_fast_len(-1);
%!   error('no error thrown');
%! catch err
%!   assert(err.identifier, 'ricemath:spectralcore:invalid_input');
%! end

%!test
%! % An error of the C library keeps its status name and the detail text.
%! try
%!   ricemath.spectralcore.next_fast_len(0);
%!   error('no error thrown');
%! catch err
%!   assert(err.identifier, 'ricemath:spectralcore:invalid_input');
%!   assert(~isempty(strfind(err.message, 'n: ')));
%! end

%!test
%! % The version is the version of Cargo.toml.
%! text = fileread(fullfile(repo_root(), 'Cargo.toml'));
%! tokens = regexp(text, 'version\s*=\s*"([^"]+)"', 'tokens', 'once');
%! assert(ricemath.spectralcore.version(), tokens{1});

%!test
%! % Every bound function has a wrapper file.
%! names = ricemath_spectralcore_mex('functions');
%! names = names(cellfun(@isempty, regexp(names, '_f32$')));
%! assert(numel(names) > 0);
%! folder = fullfile(repo_root(), 'matlab', 'generated', '+ricemath', '+spectralcore');
%! for k = 1:numel(names)
%!   assert(exist(fullfile(folder, [names{k} '.m']), 'file') == 2, names{k});
%! end
