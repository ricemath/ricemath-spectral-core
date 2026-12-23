function test_shapes()
    % TEST_SHAPES  Tests of the wrappers with slice and buffer arguments.
    %
    %   Run through run_tests(). Each expected bit pattern comes from one run of the Rust
    %   function through the C library, for the input shown in the test. A column vector holds
    %   the result; a complex result is listed as re, im, re, im, ...; a variance result adds
    %   the rows re, im and covariance.
    %
    % Copyright (c) 2026 Kevin J. Rice
    % The %! blocks below hold the tests.
end

%!function h = bits(v)
%!  h = cellstr(dec2hex(typecast(double(v(:).'), 'uint64'), 16)).';
%!endfunction

%!function v = flatu(r)
%!  o = r.out(:).';
%!  v = [real(o); imag(o); r.variance.re(:).'; r.variance.im(:).'; r.variance.covariance(:).'];
%!endfunction

%!function check_id(fcn, id)
%!  try
%!    fcn();
%!    error('no error thrown');
%!  catch err
%!    assert(err.identifier, id);
%!  end
%!endfunction

%!test
%! % One bad length for each wrapper throws the length identifier.
%! S = 'ricemath:spectralcore:length';
%! cx = complex([1; 2; 3; 4], [0; 1; 0; -1]);
%! check_id(@() ricemath.spectralcore.dft_direct([], 0, 0), S);
%! check_id(@() ricemath.spectralcore.dft_direct_u(cx, [1; 2], 0, 0), S);
%! check_id(@() ricemath.spectralcore.fft([], 0, 0), S);
%! check_id(@() ricemath.spectralcore.fft_u(cx, [1; 2], 0, 0), S);
%! check_id(@() ricemath.spectralcore.rfft([], 0), S);
%! check_id(@() ricemath.spectralcore.rfft_u([1; 2; 3; 4], [1; 2], 0), S);
%! check_id(@() ricemath.spectralcore.irfft(complex([10; -2; -2]), 0, 9), S);
%! check_id(@() ricemath.spectralcore.irfft_u(complex([10; -2; -2]), [1; 2], 0, 4), S);
%! check_id(@() ricemath.spectralcore.fftn(cx, [3 2], 0, 0, 0), S);
%! check_id(@() ricemath.spectralcore.fftn_u(cx, complex(1), [3 2], 0, 0, 0), S);
%! check_id(@() ricemath.spectralcore.fftshift(cx, [3 2], 0), S);
%! check_id(@() ricemath.spectralcore.ifftshift(cx, [3 2], 0), S);
%! check_id(@() ricemath.spectralcore.real_transform([], 1, 0), S);
%! check_id(@() ricemath.spectralcore.inverse_real_transform([], 1, 0), S);
%! check_id(@() ricemath.spectralcore.real_transform_u([1; 2; 3; 4], [1; 2], 1, 0), S);
%! check_id(@() ricemath.spectralcore.transform_axes(cx, [3 2], [1 1], 0), S);
%! check_id(@() ricemath.spectralcore.transform_axes_u(cx, complex(1), [3 2], [1 1], 0), S);

%!test
%! % A bad value of the other kinds throws the invalid input identifier.
%! I = 'ricemath:spectralcore:invalid_input';
%! cx = complex([1; 2; 3; 4], [0; 1; 0; -1]);
%! check_id(@() ricemath.spectralcore.fft_batch(cx, [0 2 5], 0, 0), I);
%! check_id(@() ricemath.spectralcore.fft_batch_u(cx, complex(1), [0 2 5], 0, 0), I);
%! check_id(@() ricemath.spectralcore.fftfreq(0, 4), I);
%! check_id(@() ricemath.spectralcore.rfftfreq(4, 0), I);
%! check_id(@() ricemath.spectralcore.fftn_scratch_len([-1 2], 0), I);
%! check_id(@() ricemath.spectralcore.transform_axes_scratch_len([2 3], 0.5), I);
%! check_id(@() ricemath.spectralcore.fft_batch_scratch_len([0 -1]), I);
%! check_id(@() ricemath.spectralcore.rfft([1; 2], 7), I);

%!test
%! % A row vector gives the same result as a column vector; the result is a column.
%! a = ricemath.spectralcore.rfft([1 2 3 4 5], 0);
%! b = ricemath.spectralcore.rfft([1; 2; 3; 4; 5], 0);
%! assert(size(a), [3 1]);
%! assert(bits(real(a)), bits(real(b)));

%!test
%! % An empty vector is allowed where Rust allows an empty slice: no axes, one axis length.
%! x = complex([1; 2; 3; 4], 0);
%! r = ricemath.spectralcore.fftshift(x, 4, zeros(1, 0));
%! assert(bits(real(r)), bits(real(x)));

%!test
%! % A single input is used as double and the result is double.
%! r = ricemath.spectralcore.rfft(single([1; 2; 3; 4]), 0);
%! assert(class(r), 'double');
%! assert(bits(real(r)), bits(real(ricemath.spectralcore.rfft([1; 2; 3; 4], 0))));

%!test
%! % dft_direct: expected bits from one run of the Rust function
%! r = ricemath.spectralcore.dft_direct(complex([1;2;3;4], [0;1;0;-1]), 0, 0);
%! assert(bits([real(r(:)).'; imag(r(:)).']), {'4024000000000000', '0000000000000000', ...
%!   '3CB0000000000000', '3FFFFFFFFFFFFFFE', 'C000000000000000', 'BCC8000000000000', ...
%!   'C010000000000000', 'C000000000000001'});

%!test
%! % dft_direct_u: expected bits from one run of the Rust function
%! r = ricemath.spectralcore.dft_direct_u(complex([1;2;3;4], [0;1;0;-1]), complex(0.5, 0.25), 0, 0);
%! assert(bits(flatu(r)), {'4024000000000000', '0000000000000000', '3FF0000000000000', ...
%!   '3FD0000000000000', '0000000000000000', '3CB0000000000000', '3FFFFFFFFFFFFFFE', ...
%!   '3FE4000000000000', '3FE4000000000000', '3C7A79394C9E8A0A', 'C000000000000000', ...
%!   'BCC8000000000000', '3FF0000000000000', '3FD0000000000000', '3C8A79394C9E8A0A', ...
%!   'C010000000000000', 'C000000000000001', '3FE4000000000000', '3FE4000000000000', ...
%!   '3C7A79394C9E8A0B'});

%!test
%! % fft: expected bits from one run of the Rust function
%! r = ricemath.spectralcore.fft(complex([1;2;3;4], [0;1;0;-1]), 0, 1);
%! assert(bits([real(r(:)).'; imag(r(:)).']), {'4014000000000000', '0000000000000000', ...
%!   '0000000000000000', '3FF0000000000000', 'BFF0000000000000', '0000000000000000', ...
%!   'C000000000000000', 'BFF0000000000000'});

%!test
%! % fft_u: expected bits from one run of the Rust function
%! r = ricemath.spectralcore.fft_u(complex([1;2;3;4], [0;1;0;-1]), ...
%!   complex([0.5;0.25;0.125;0.5], [0.5;0.25;0.125;0.0625]), 1, 0);
%! assert(bits(flatu(r)), {'4004000000000000', '0000000000000000', '3FA2800000000000', ...
%!   '3F95400000000000', '0000000000000000', 'BFF0000000000000', 'BFE0000000000000', ...
%!   '3F95400000000000', '3FA2800000000000', '0000000000000000', 'BFE0000000000000', ...
%!   '0000000000000000', '3FA2800000000000', '3F95400000000000', '0000000000000000', ...
%!   '0000000000000000', '3FE0000000000000', '3F95400000000000', '3FA2800000000000', ...
%!   '0000000000000000'});

%!test
%! % rfft: expected bits from one run of the Rust function
%! r = ricemath.spectralcore.rfft([1;2;3;4;5], 0);
%! assert(bits([real(r(:)).'; imag(r(:)).']), {'402E000000000000', '0000000000000000', ...
%!   'C003FFFFFFFFFFFE', '400B87134F909657', 'C003FFFFFFFFFFFE', '3FE9FE5AFA1BBA1C'});

%!test
%! % rfft_u: expected bits from one run of the Rust function
%! r = ricemath.spectralcore.rfft_u([1;2;3;4;5], 0.5, 0);
%! assert(bits(flatu(r)), {'402E000000000000', '0000000000000000', '3FF4000000000000', ...
%!   '0000000000000000', '0000000000000000', 'C003FFFFFFFFFFFE', '400B87134F909657', ...
%!   '3FE4000000000000', '3FE4000000000000', '0000000000000000', 'C003FFFFFFFFFFFE', ...
%!   '3FE9FE5AFA1BBA1C', '3FE4000000000000', '3FE4000000000000', '0000000000000000'});

%!test
%! % irfft: expected bits from one run of the Rust function
%! r = ricemath.spectralcore.irfft(complex([10;-2;-2], [0;2;0]), 0, 4);
%! assert(bits(r), {'3FF0000000000000', '4000000000000000', '4008000000000000', ...
%!   '4010000000000000'});

%!test
%! % irfft_u: expected bits from one run of the Rust function
%! r = ricemath.spectralcore.irfft_u(complex([10;-2;-2], [0;2;0]), complex(0.5, 0.25), 0, 4);
%! assert(bits([r.out(:).'; r.out_std_dev(:).']), {'3FF0000000000000', '3FD3988E1409212E', ...
%!   '4000000000000000', '3FCBB67AE8584CAA', '4008000000000000', '3FD3988E1409212E', ...
%!   '4010000000000000', '3FCBB67AE8584CAA'});

%!test
%! % fftn: expected bits from one run of the Rust function
%! r = ricemath.spectralcore.fftn(complex([1;2;3;4], [0;1;0;-1]), [2 2], [0 1], 0, 0);
%! assert(bits([real(r(:)).'; imag(r(:)).']), {'4024000000000000', '0000000000000000', ...
%!   'C000000000000000', '0000000000000000', 'C010000000000000', '4000000000000000', ...
%!   '0000000000000000', 'C000000000000000'});

%!test
%! % fftn_u: expected bits from one run of the Rust function
%! r = ricemath.spectralcore.fftn_u(complex([1;2;3;4], [0;1;0;-1]), complex(0.5, 0.25), ...
%!   [2 2], [0 1], 0, 0);
%! assert(bits(flatu(r)), {'4024000000000000', '0000000000000000', '3FF0000000000000', ...
%!   '3FD0000000000000', '0000000000000000', 'C000000000000000', '0000000000000000', ...
%!   '3FF0000000000000', '3FD0000000000000', '0000000000000000', 'C010000000000000', ...
%!   '4000000000000000', '3FF0000000000000', '3FD0000000000000', '0000000000000000', ...
%!   '0000000000000000', 'C000000000000000', '3FF0000000000000', '3FD0000000000000', ...
%!   '0000000000000000'});

%!test
%! % fftfreq: expected bits from one run of the Rust function
%! r = ricemath.spectralcore.fftfreq(0.5, 5);
%! assert(bits(r), {'0000000000000000', '3FD999999999999A', '3FE999999999999A', ...
%!   'BFE999999999999A', 'BFD999999999999A'});

%!test
%! % rfftfreq: expected bits from one run of the Rust function
%! r = ricemath.spectralcore.rfftfreq(6, 0.5);
%! assert(bits(r), {'0000000000000000', '3FD5555555555555', '3FE5555555555555', ...
%!   '3FF0000000000000'});

%!test
%! % fftshift: expected bits from one run of the Rust function
%! r = ricemath.spectralcore.fftshift(complex([1;2;3;4], [0;1;0;-1]), [2 2], [0 1]);
%! assert(bits([real(r(:)).'; imag(r(:)).']), {'4010000000000000', 'BFF0000000000000', ...
%!   '4008000000000000', '0000000000000000', '4000000000000000', '3FF0000000000000', ...
%!   '3FF0000000000000', '0000000000000000'});

%!test
%! % ifftshift: expected bits from one run of the Rust function
%! r = ricemath.spectralcore.ifftshift(complex((1:5).', 0), 5, 0);
%! assert(bits([real(r(:)).'; imag(r(:)).']), {'4008000000000000', '0000000000000000', ...
%!   '4010000000000000', '0000000000000000', '4014000000000000', '0000000000000000', ...
%!   '3FF0000000000000', '0000000000000000', '4000000000000000', '0000000000000000'});

%!test
%! % real_transform: expected bits from one run of the Rust function
%! r = ricemath.spectralcore.real_transform([1;2;3;4], 1, 0);
%! assert(bits(r), {'4034000000000000', 'C0193C0D303BBF21', 'BCC0000000000000', ...
%!   'BFDCB1A0AB4DC31C'});

%!test
%! % inverse_real_transform: expected bits from one run of the Rust function
%! r = ricemath.spectralcore.inverse_real_transform([1;2;3;4], 1, 0);
%! assert(bits(r), {'3FF7FFCF03E80418', 'BFF234B4F93327E4', '3FD4F0F8B14EEC26', ...
%!   'BFC83AC1B844B9E4'});

%!test
%! % real_transform_u: expected bits from one run of the Rust function
%! r = ricemath.spectralcore.real_transform_u([1;2;3;4], 0.5, 1, 0);
%! assert(bits([r.out(:).'; r.out_std_dev(:).']), {'4034000000000000', '4000000000000000', ...
%!   'C0193C0D303BBF21', '3FF6A09E667F3BCD', 'BCC0000000000000', '3FF6A09E667F3BCD', ...
%!   'BFDCB1A0AB4DC31C', '3FF6A09E667F3BCD'});

%!test
%! % transform_axes: expected bits from one run of the Rust function
%! r = ricemath.spectralcore.transform_axes(complex([1;2;3;4], [0;1;0;-1]), [2 2], [1 2], 0);
%! assert(bits([real(r(:)).'; imag(r(:)).']), {'4014000000000000', '0000000000000000', ...
%!   'BFF0000000000000', '0000000000000000', 'C000000000000000', '3FF0000000000000', ...
%!   '0000000000000000', 'BFF0000000000000'});

%!test
%! % transform_axes_u: expected bits from one run of the Rust function
%! r = ricemath.spectralcore.transform_axes_u(complex([1;2;3;4], [0;1;0;-1]), complex(0.5, ...
%!   0.25), [2 2], [1 2], 0);
%! assert(bits(flatu(r)), {'4014000000000000', '0000000000000000', '3FD0000000000000', ...
%!   '3FB0000000000000', '0000000000000000', 'BFF0000000000000', '0000000000000000', ...
%!   '3FD0000000000000', '3FB0000000000000', '0000000000000000', 'C000000000000000', ...
%!   '3FF0000000000000', '3FD0000000000000', '3FB0000000000000', '0000000000000000', ...
%!   '0000000000000000', 'BFF0000000000000', '3FD0000000000000', '3FB0000000000000', ...
%!   '0000000000000000'});

%!test
%! % fft_batch: expected bits from one run of the Rust function
%! r = ricemath.spectralcore.fft_batch(complex([1;2;3;4], [0;1;0;-1]), [0 1 4], 0, 0);
%! assert(bits([real(r(:)).'; imag(r(:)).']), {'3FF0000000000000', '0000000000000000', ...
%!   '4022000000000000', '0000000000000000', 'BFE4498517A7B346', '4002ED9EBA16132A', ...
%!   'C002ED9EBA161328', '3FE4498517A7B350'});

%!test
%! % fft_batch_u: expected bits from one run of the Rust function
%! r = ricemath.spectralcore.fft_batch_u(complex([1;2;3;4], [0;1;0;-1]), complex(0.5, 0.25), ...
%!   [0 1 4], 0, 0);
%! assert(bits(flatu(r)), {'3FF0000000000000', '0000000000000000', '3FD0000000000000', ...
%!   '3FB0000000000000', '0000000000000000', '4022000000000000', '0000000000000000', ...
%!   '3FE8000000000000', '3FC8000000000000', '0000000000000000', 'BFE4498517A7B346', ...
%!   '4002ED9EBA16132A', '3FDE000000000001', '3FDDFFFFFFFFFFFF', '0000000000000000', ...
%!   'C002ED9EBA161328', '3FE4498517A7B350', '3FDE000000000001', '3FDDFFFFFFFFFFFF', ...
%!   '0000000000000000'});

%!test
%! % fftn_scratch_len: expected bits from one run of the Rust function
%! assert(ricemath.spectralcore.fftn_scratch_len([2 3], [0 1]), 12);

%!test
%! % transform_axes_scratch_len: expected bits from one run of the Rust function
%! assert(ricemath.spectralcore.transform_axes_scratch_len([2 3], [1 3]), 28);

%!test
%! % fft_batch_scratch_len: expected bits from one run of the Rust function
%! assert(ricemath.spectralcore.fft_batch_scratch_len([0 1 4]), 6);
