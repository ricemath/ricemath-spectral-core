function test_pkg()
    % TEST_PKG  Build the Octave package, install it in a temporary prefix and call it.
    %
    %   Run through run_tests(). The test uses a temporary pkg prefix and list file, loads the
    %   package, calls one function and removes everything. Nothing is written into the tree.
    %
    % Copyright (c) 2026 Kevin J. Rice
    % The %! blocks below hold the tests.
end

%!function root = repo_root()
%!  root = fileparts(fileparts(fileparts(which('run_tests'))));
%!endfunction

%!function absolute_path(root, mex_file)
%!  % pkg install changes the folder and drops relative path entries: add absolute ones.
%!  addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
%!          fileparts(mex_file), fileparts(which('run_tests')));
%!endfunction

%!function names = tree_state(folder)
%!  [status, names] = system(sprintf('find "%s" -type f -printf "%%p %%s %%T@\n" | sort', folder));
%!  assert(status, 0);
%!endfunction

%!function clean_up(work, old_prefix, old_arch, old_list)
%!  try
%!    pkg('unload', 'ricemath-spectralcore');
%!    pkg('uninstall', 'ricemath-spectralcore');
%!  catch
%!  end
%!  pkg('prefix', old_prefix, old_arch);
%!  pkg('local_list', old_list);
%!  confirm_recursive_rmdir(false, 'local');
%!  if exist(work, 'dir')
%!    rmdir(work, 's');
%!  end
%!endfunction

%!test
%! % build_pkg, pkg install -local, pkg load and one call from the temporary prefix.
%! root = repo_root();
%! mex_file = which('ricemath_spectralcore_mex');
%! assert(~isempty(mex_file));
%! absolute_path(root, mex_file);
%! before = tree_state(fullfile(root, 'matlab'));
%! work = tempname();
%! mkdir(work);
%! [old_prefix, old_arch] = pkg('prefix');
%! old_list = pkg('local_list');
%! cleanup = onCleanup(@() clean_up(work, old_prefix, old_arch, old_list));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! tarball = build_pkg(fullfile(work, 'out'), mex_file);
%! assert(exist(tarball, 'file'), 2);
%! assert(~isempty(strfind(tarball, 'ricemath-spectralcore-')));
%! pkg('prefix', fullfile(work, 'prefix'), fullfile(work, 'arch'));
%! pkg('local_list', fullfile(work, 'octave_packages'));
%! pkg('install', '-local', tarball);
%! pkg('load', 'ricemath-spectralcore');
%! assert(ricemath.spectralcore.next_fast_len(13), 15);
%! assert(~isempty(strfind(which('ricemath_spectralcore_mex'), work)));
%! assert(tree_state(fullfile(root, 'matlab')), before);

%!test
%! % The tarball holds DESCRIPTION, INDEX, both licence files and the version of Cargo.toml.
%! root = repo_root();
%! mex_file = which('ricemath_spectralcore_mex');
%! absolute_path(root, mex_file);
%! work = tempname();
%! mkdir(work);
%! cleanup = onCleanup(@() rmdir(work, 's'));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! tarball = build_pkg(work, mex_file);
%! [status, listing] = system(sprintf('tar -tzf "%s"', tarball));
%! assert(status, 0);
%! for name = {'DESCRIPTION', 'INDEX', 'LICENSE-MIT', 'LICENSE-APACHE'}
%!   assert(~isempty(strfind(listing, ['/' name{1} char(10)])), name{1});
%! end
%! cargo = fileread(fullfile(root, 'Cargo.toml'));
%! tokens = regexp(cargo, 'version\s*=\s*"([^"]+)"', 'tokens', 'once');
%! description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
%! assert(regexp(description, ['Version: ' regexptranslate('escape', tokens{1}) '\n'], 'once') > 0);
%! assert(~isempty(strfind(tarball, ['ricemath-spectralcore-' tokens{1} '.tar.gz'])));
