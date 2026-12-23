function test_errors()
    % TEST_ERRORS  Error forms of the call helper: one output throws, two outputs return err.
    %
    %   Run through run_tests(). The one-output form throws ricemath:spectralcore:<kind name>.
    %   The two-output form never throws for a C status: out is [] and err holds status,
    %   kind_name, message, argument and reason (the detail fields of the C library).
    %
    % Copyright (c) 2026 Kevin J. Rice
    % The %! blocks below hold the tests.
end

%!test
%! % invalid_input (status 1): a norm code outside 0 to 2, one output throws.
%! id = '';
%! try
%!   ricemath.spectralcore.fft([1; 2; 3; 4], 0, 9);
%! catch caught
%!   id = caught.identifier;
%! end
%! assert(id, 'ricemath:spectralcore:invalid_input');

%!test
%! % invalid_input (status 1), two outputs: no throw, err holds the detail fields.
%! [r, err] = ricemath_spectralcore_call('fft', 'out:c', 'Cii', [1; 2; 3; 4], 0, 9);
%! assert(r, []);
%! assert(err.status, 1);
%! assert(err.kind_name, 'invalid_input');
%! assert(ischar(err.argument) && ~isempty(err.argument));
%! assert(ischar(err.reason) && ~isempty(err.reason));
%! assert(err.message, [err.argument ': ' err.reason]);

%!test
%! % length (status 2): the shape does not fit the samples; one output throws.
%! id = '';
%! try
%!   ricemath.spectralcore.fftn([1; 2; 3], [2; 2], 0, 0, 0);
%! catch caught
%!   id = caught.identifier;
%! end
%! assert(id, 'ricemath:spectralcore:length');

%!test
%! % length (status 2), two outputs: no throw, err holds the detail fields.
%! [r, err] = ricemath_spectralcore_call('fftn', 'out:c', 'CZZii', [1; 2; 3], [2; 2], 0, 0, 0);
%! assert(r, []);
%! assert(err.status, 2);
%! assert(err.kind_name, 'length');
%! assert(ischar(err.argument) && ~isempty(err.argument));
%! assert(ischar(err.reason) && ~isempty(err.reason));

%!test
%! % polar at a value that is zero within its uncertainty: status 1, argument value.
%! v = struct('re', 1, 'im', 1, 'covariance', 0);
%! names = {'amplitude', 'amplitude_std_dev', 'phase', 'phase_std_dev'};
%! [r, err] = ricemath_spectralcore_call('polar', names, 'cv', 0, v);
%! assert(r, []);
%! assert(err.status, 1);
%! assert(err.argument, 'value');

%!test
%! % A success in the two-output form: err is [] and out is the result of the one-output form.
%! [r, err] = ricemath_spectralcore_call('next_fast_len', {}, 'r', 7);
%! assert(err, []);
%! assert(r, ricemath.spectralcore.next_fast_len(7));

%!test
%! % A wrong count of arguments is invalid_input in both forms; other errors are not caught.
%! [r, err] = ricemath_spectralcore_call('next_fast_len', {}, 'r');
%! assert(r, []);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.status, 1);
