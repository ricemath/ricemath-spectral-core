function failures = run_tests()
    % RUN_TESTS  Run the %!test blocks of every matlab/tests/test_*.m file.
    %
    %   failures = run_tests()
    %
    %   Returns the number of failed blocks. Use exit(run_tests()) in a script.
    %
    % Copyright (c) 2026 Kevin J. Rice
    folder = fileparts(mfilename('fullpath'));
    files = dir(fullfile(folder, 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        [~, name] = fileparts(files(k).name);
        [passed, total] = test(name, 'quiet', 1);
        printf('%s: %d of %d passed\n', name, passed, total);
        failures = failures + (total - passed);
    end
end
