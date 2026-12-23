function tarball = build_pkg(out_dir, mex_file)
    % BUILD_PKG  Build the Octave package tarball ricemath-spectralcore-<version>.tar.gz.
    %
    %   tarball = build_pkg(out_dir, mex_file)
    %
    %   Copies matlab/src, matlab/generated/+ricemath, the MEX file, DESCRIPTION, an INDEX
    %   and both licence files into a staging folder under out_dir, and writes the tarball
    %   in out_dir. It never writes into the source tree. Returns the path of the tarball.
    %
    % Copyright (c) 2026 Kevin J. Rice
    pkg_dir = fileparts(mfilename('fullpath'));
    root = fileparts(fileparts(pkg_dir));
    if ~exist(mex_file, 'file')
        error('build_pkg:mex_file', 'build_pkg: MEX file not found: %s', mex_file);
    end
    description = fileread(fullfile(pkg_dir, 'DESCRIPTION'));
    tokens = regexp(description, 'Version:\s*(\S+)', 'tokens', 'once');
    version = tokens{1};
    name = ['ricemath-spectralcore-' version];
    if ~exist(out_dir, 'dir')
        mkdir(out_dir);
    end
    stage = fullfile(out_dir, 'stage');
    top = fullfile(stage, name);
    inst = fullfile(top, 'inst');
    mkdir(inst);
    copy_all(fullfile(root, 'matlab', 'src', '*.m'), inst);
    copy_all(mex_file, inst);
    mkdir(fullfile(inst, '+ricemath'));
    copy_tree(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(fullfile(pkg_dir, 'DESCRIPTION'), fullfile(top, 'DESCRIPTION'));
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(top, 'LICENSE-MIT'));
    copyfile(fullfile(root, 'LICENSE-APACHE'), fullfile(top, 'LICENSE-APACHE'));
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(top, 'COPYING'));
    write_index(top, root);
    [status, message] = system(sprintf('tar -czf "%s" -C "%s" "%s"', ...
                                       fullfile(out_dir, [name '.tar.gz']), stage, name));
    if status ~= 0
        error('build_pkg:tar', 'build_pkg: tar failed: %s', message);
    end
    tarball = fullfile(out_dir, [name '.tar.gz']);
end

function copy_all(pattern, target)
    % Copy every file that matches the pattern into the folder target.
    files = glob(pattern);
    for k = 1:numel(files)
        copyfile(files{k}, target);
    end
end

function copy_tree(source, target)
    % Copy the content of the folder source into the folder target.
    [status, message] = copyfile(fullfile(source, '*'), target);
    if ~status
        error('build_pkg:copy', 'build_pkg: copy failed: %s', message);
    end
end

function write_index(top, root)
    % Write the INDEX file from the list of bound functions of the generator.
    [status, text] = system(sprintf('python3 -I "%s" --list', ...
                                    fullfile(root, 'tools', 'matlab', 'gen_mex.py')));
    if status ~= 0
        error('build_pkg:index', 'build_pkg: gen_mex.py --list failed: %s', text);
    end
    names = strsplit(strtrim(text), "\n");
    fid = fopen(fullfile(top, 'INDEX'), 'w');
    fprintf(fid, 'ricemath >> ricemath-spectralcore\nspectralcore\n');
    fprintf(fid, '  %s\n', names{:});
    fprintf(fid, '  version\n');
    fclose(fid);
end
