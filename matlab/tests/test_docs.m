function test_docs()
    % TEST_DOCS  Keep docs/matlab.md equal to matlab/examples/example.m and its output.
    %
    %   Run through run_tests(). The %! blocks below hold the tests.
    %
    % Copyright (c) 2026 Kevin J. Rice
end

%!function root = repo_root()
%!  root = fileparts(fileparts(fileparts(which('run_tests'))));
%!endfunction

%!function lines = block_after(text, marker, language)
%!  % Lines of the first fenced block of the given language after the marker.
%!  start = strfind(text, marker);
%!  assert(~isempty(start), ['marker not found: ' marker]);
%!  rest = text(start(1) + numel(marker):end);
%!  open = strfind(rest, ['```' language char(10)]);
%!  assert(~isempty(open), ['block not found: ' language]);
%!  rest = rest(open(1) + numel(language) + 4:end);
%!  close = strfind(rest, [char(10) '```']);
%!  lines = strsplit(rest(1:close(1)), char(10));
%!  if isempty(lines{end})
%!    lines(end) = [];
%!  end
%!endfunction

%!test
%! % The output of the example equals the text block of the document, line by line.
%! root = repo_root();
%! text = fileread(fullfile(root, 'docs', 'matlab.md'));
%! expected = block_after(text, '<!-- expected output of matlab/examples/example.m -->', 'text');
%! addpath(fullfile(root, 'matlab', 'examples'));
%! output = evalc('example');
%! got = strsplit(output, char(10));
%! if isempty(got{end})
%!   got(end) = [];
%! end
%! for k = 1:max(numel(got), numel(expected))
%!   assert(k <= numel(got) && k <= numel(expected), ...
%!          'docs/matlab.md: output line count differs at line %d', k);
%!   assert(strcmp(got{k}, expected{k}), ...
%!          'docs/matlab.md: output line %d differs: "%s" vs "%s"', ...
%!          k, expected{k}, got{k});
%! end

%!test
%! % The matlab block of the Quick start equals the script.
%! root = repo_root();
%! text = fileread(fullfile(root, 'docs', 'matlab.md'));
%! shown = block_after(text, '## Quick start', 'matlab');
%! script = strsplit(fileread(fullfile(root, 'matlab', 'examples', 'example.m')), char(10));
%! if isempty(script{end})
%!   script(end) = [];
%! end
%! assert(numel(shown), numel(script));
%! for k = 1:numel(script)
%!   assert(strcmp(shown{k}, script{k}), 'docs/matlab.md: script line %d differs', k);
%! end

%!test
%! % The document names every function of gen_mex.py --list.
%! root = repo_root();
%! text = fileread(fullfile(root, 'docs', 'matlab.md'));
%! gen = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
%! [status, listing] = system(sprintf('python3 -I "%s" --list', gen));
%! assert(status, 0);
%! names = strsplit(strtrim(listing), char(10));
%! for k = 1:numel(names)
%!   assert(~isempty(strfind(text, ['### `' names{k} '`'])), 'docs/matlab.md misses %s', names{k});
%! end
