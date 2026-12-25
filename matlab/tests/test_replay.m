function test_replay()
    % TEST_REPLAY  Replay of every row of the fixture results file through the public wrappers.
    %
    %   Run through run_tests(). The file named by RICEMATH_SPECTRAL_CORE_RESULTS holds one R line
    %   for each fixture row, written by the Rust core (see the section "Fixture results file" of
    %   docs/c-api.md). Each line gives the same status, result bits and detail field here.
    %
    % Copyright (c) 2026 Kevin J. Rice
    % The %! blocks below hold the tests.
end

%!function lines = replay_lines()
%!  path = getenv('RICEMATH_SPECTRAL_CORE_RESULTS');
%!  if isempty(path)
%!    error('test_replay:no_results', ...
%!          'RICEMATH_SPECTRAL_CORE_RESULTS is not set: no fixture results file');
%!  end
%!  fid = fopen(path, 'r');
%!  if fid < 0
%!    error('test_replay:no_file', ...
%!          'RICEMATH_SPECTRAL_CORE_RESULTS names a file that cannot be read: %s', path);
%!  end
%!  text = fread(fid, Inf, 'char=>char').';
%!  fclose(fid);
%!  lines = strsplit(strtrim(text), "\n");
%!endfunction

%!function items = split_items(field)
%!  % A list with commas; the text - is the empty list.
%!  if strcmp(field, '-')
%!    items = {};
%!  else
%!    items = strsplit(field, ',');
%!  end
%!endfunction

%!function [items, pos] = take_slice(tokens, pos, per)
%!  % A slice: n and its length, then per items for each element.
%!  n = str2double(tokens{pos}(2:end)) * per;
%!  items = tokens(pos + 1:pos + n);
%!  pos = pos + n + 1;
%!endfunction

%!function v = floats_of(items)
%!  v = zeros(numel(items), 1);
%!  for k = 1:numel(items)
%!    v(k) = hex2num(items{k});
%!  end
%!endfunction

%!function v = complex_of(items)
%!  f = floats_of(items);
%!  v = complex(f(1:2:end), f(2:2:end));
%!endfunction

%!function v = ints_of(items)
%!  v = zeros(numel(items), 1);
%!  for k = 1:numel(items)
%!    v(k) = str2double(items{k}(2:end));
%!  end
%!endfunction

%!function s = text_of(token)
%!  % A text item: t and the UTF-8 bytes in hexadecimal digits.
%!  hex = token(2:end);
%!  s = char(hex2dec(reshape(hex, 2, []).').');
%!endfunction

%!function code = way_of(name)
%!  % Direction code: 0 forward, 1 inverse.
%!  code = double(~strcmp(name, 'forward'));
%!endfunction

%!function code = norm_of(name)
%!  % Norm code: 0 backward, 1 ortho, 2 forward.
%!  code = find(strcmp({'backward', 'ortho', 'forward'}, name)) - 1;
%!endfunction

%!function code = kind_of(name)
%!  % Real transform code 0 to 7: DCT 1 to 4, DST 1 to 4.
%!  code = find(strcmp({'dct1', 'dct2', 'dct3', 'dct4', 'dst1', 'dst2', 'dst3', 'dst4'}, name)) - 1;
%!endfunction

%!function code = axis_of(name)
%!  % Axis code of a mixed transform: 0 none, 1 forward, 3 plus the real kind.
%!  code = 0;
%!  if strcmp(name, 'fft')
%!    code = 1;
%!  elseif ~strcmp(name, 'none')
%!    code = 3 + kind_of(name);
%!  end
%!endfunction

%!function bits = flat_bits(v)
%!  % Bits of a real list as 16 lowercase hexadecimal digits each.
%!  bits = cell(1, numel(v));
%!  for k = 1:numel(v)
%!    bits{k} = num2hex(v(k));
%!  end
%!endfunction

%!function bits = complex_bits(v)
%!  bits = flat_bits(reshape([real(v(:)).'; imag(v(:)).'], 1, []));
%!endfunction

%!function bits = call_row(fn, t)
%!  % Run one row through the public wrapper; t holds the argument tokens.
%!  switch fn
%!    case 'dft'
%!      [items, ~] = take_slice(t, 3, 2);
%!      r = ricemath.spectralcore.fft(complex_of(items), way_of(text_of(t{1})), ...
%!                                    norm_of(text_of(t{2})));
%!      bits = complex_bits(r);
%!    case 'dft_u'
%!      [items, ~] = take_slice(t, 2, 2);
%!      sd = complex_of(items);
%!      n = numel(sd);
%!      way = way_of(text_of(t{1}));
%!      r = ricemath.spectralcore.fft_u(ones(n, 1), sd, way, 0);
%!      back = 1;
%!      if way == 1
%!        back = n * n;
%!      end
%!      v = [r.variance.re(:), r.variance.im(:), r.variance.covariance(:)].' * back;
%!      bits = flat_bits(v(:));
%!    case 'rfft'
%!      [items, ~] = take_slice(t, 1, 1);
%!      bits = complex_bits(ricemath.spectralcore.rfft(floats_of(items), 0));
%!    case 'real_transform'
%!      [items, ~] = take_slice(t, 2, 1);
%!      bits = flat_bits(ricemath.spectralcore.real_transform(floats_of(items), ...
%!                                                        kind_of(text_of(t{1})), 0));
%!    case 'fftn'
%!      [shape, pos] = take_slice(t, 1, 1);
%!      [axes, pos] = take_slice(t, pos, 1);
%!      [items, ~] = take_slice(t, pos, 2);
%!      r = ricemath.spectralcore.fftn(complex_of(items), ints_of(shape), ints_of(axes), 0, 0);
%!      bits = complex_bits(r);
%!    case 'mixed'
%!      [shape, pos] = take_slice(t, 1, 1);
%!      [names, pos] = take_slice(t, pos, 1);
%!      [items, ~] = take_slice(t, pos, 2);
%!      kinds = zeros(numel(names), 1);
%!      for k = 1:numel(names)
%!        kinds(k) = axis_of(text_of(names{k}));
%!      end
%!      r = ricemath.spectralcore.transform_axes(complex_of(items), ints_of(shape), kinds, 0);
%!      bits = complex_bits(r);
%!    case 'fftfreq'
%!      bits = flat_bits(ricemath.spectralcore.fftfreq(hex2num(t{2}), str2double(t{1}(2:end))));
%!    case 'rfftfreq'
%!      bits = flat_bits(ricemath.spectralcore.rfftfreq(str2double(t{1}(2:end)), hex2num(t{2})));
%!    case 'next_fast_len'
%!      bits = {sprintf('i%d', ricemath.spectralcore.next_fast_len(str2double(t{1}(2:end))))};
%!    case 'polar'
%!      f = floats_of(t);
%!      v = struct('re', f(3), 'im', f(4), 'covariance', f(5));
%!      r = ricemath.spectralcore.polar(complex(f(1), f(2)), v);
%!      bits = flat_bits([r.amplitude, r.amplitude_std_dev, r.phase, r.phase_std_dev]);
%!    otherwise
%!      error('test_replay:unknown', 'no wrapper for the function %s', fn);
%!  end
%!endfunction

%!function [status, detail, bits] = replay_row(fn, t)
%!  % Status, detail field and result bits of one row; a C status is caught, not hidden.
%!  kinds = {'ok', 'invalid_input', 'length', 'overflow', 'null_pointer', 'internal'};
%!  status = 0;
%!  detail = '-';
%!  bits = {};
%!  try
%!    bits = call_row(fn, t);
%!  catch caught
%!    prefix = 'ricemath:spectralcore:';
%!    if ~strncmp(caught.identifier, prefix, numel(prefix))
%!      rethrow(caught);
%!    end
%!    status = find(strcmp(kinds, caught.identifier(numel(prefix) + 1:end))) - 1;
%!    cut = strfind(caught.message, ': ');
%!    detail = caught.message(1:cut(1) - 1);
%!  end
%!endfunction

%!function [diffs, count, declared] = replay_all()
%!  % Replay every R line; diffs holds one text for each difference.
%!  lines = replay_lines();
%!  diffs = {};
%!  count = 0;
%!  declared = -1;
%!  for k = 1:numel(lines)
%!    f = strsplit(lines{k}, "\t", 'CollapseDelimiters', false);
%!    if strcmp(f{1}, 'END')
%!      declared = str2double(f{2});
%!      continue
%!    end
%!    count = count + 1;
%!    label = strsplit(f{4}, ':');
%!    t = split_items(f{5});
%!    [status, detail, bits] = replay_row(label{1}, t);
%!    want = split_items(f{6});
%!    ok = status == str2double(f{7}) && strcmp(detail, f{8}) && isequal(bits, want);
%!    if ~ok
%!      diffs{end + 1} = sprintf(['line %s, function %s: status %d (want %s), ' ...
%!                                'detail %s (want %s), %d results (want %d)'], ...
%!                               label{2}, label{1}, status, f{7}, detail, f{8}, ...
%!                               numel(bits), numel(want));
%!    end
%!  end
%!endfunction

%!test
%! % Every R line gives the same status, result bits and detail field; the count equals END.
%! tic;
%! [diffs, count, declared] = replay_all();
%! printf('replayed %d lines of %d declared, %d differences, %.1f s\n', ...
%!        count, declared, numel(diffs), toc);
%! for k = 1:min(10, numel(diffs))
%!   printf('  %s\n', diffs{k});
%! end
%! assert(count, declared);
%! assert(count > 0);
%! assert(numel(diffs), 0);

%!test
%! % The variable RICEMATH_SPECTRAL_CORE_RESULTS unset: the test fails and the message names it.
%! old = getenv('RICEMATH_SPECTRAL_CORE_RESULTS');
%! unsetenv('RICEMATH_SPECTRAL_CORE_RESULTS');
%! message = '';
%! try
%!   replay_lines();
%! catch caught
%!   message = caught.message;
%! end
%! setenv('RICEMATH_SPECTRAL_CORE_RESULTS', old);
%! assert(~isempty(strfind(message, 'RICEMATH_SPECTRAL_CORE_RESULTS')));

%!test
%! % A - field is none, not a hex number: the detail of a success is -,
%! % and the list of a - is empty.
%! assert(split_items('-'), {});
%! [status, detail, bits] = replay_row('next_fast_len', {'i7'});
%! assert(status, 0);
%! assert(detail, '-');
%! assert(bits, {'i8'});

%!test
%! % Every function with a fixture row has a replay line; the wrappers without one are listed.
%! % The list is exact: the test fails when it changes.
%! lines = replay_lines();
%! seen = {};
%! for k = 1:numel(lines)
%!   f = strsplit(lines{k}, "\t", 'CollapseDelimiters', false);
%!   if strcmp(f{1}, 'R')
%!     name = strsplit(f{4}, ':'){1};
%!     seen{end + 1} = name;
%!   end
%! end
%! % The fixture names dft, dft_u and mixed are the wrappers fft, fft_u and transform_axes.
%! seen = unique(strrep(strrep(seen, 'mixed', 'transform_axes'), 'dft', 'fft'));
%! assert(seen, {'fft', 'fft_u', 'fftfreq', 'fftn', 'next_fast_len', 'polar', ...
%!               'real_transform', 'rfft', 'rfftfreq', 'transform_axes'});
%! folder = fileparts(which('ricemath_spectralcore_call'));
%! files = dir(fullfile(fileparts(folder), 'generated', '+ricemath', '+spectralcore', '*.m'));
%! bound = sort(cellfun(@(n) n(1:end - 2), {files.name}, 'UniformOutput', false));
%! missing = setdiff(bound, seen);
%! assert(missing, {'dft_direct', 'dft_direct_u', 'fft_batch', ...
%!                  'fft_batch_scratch_len', 'fft_batch_u', 'fft_scratch_len', ...
%!                  'fftn_scratch_len', 'fftn_u', 'fftshift', 'hartley', ...
%!                  'hartley_u', 'ifftshift', 'imdct', 'inverse_hartley', ...
%!                  'inverse_real_transform', 'inverse_walsh_hadamard', 'irfft', ...
%!                  'irfft_u', 'irfftn', 'irfftn_scratch_len', 'irfftn_u', 'mdct', ...
%!                  'real_scratch_len', 'real_transform_u', 'rfft_u', 'rfftn', ...
%!                  'rfftn_scratch_len', 'rfftn_u', ...
%!                  'transform_axes_scratch_len', 'transform_axes_u', 'version', ...
%!                  'walsh_hadamard'});
