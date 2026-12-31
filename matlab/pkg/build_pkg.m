function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage a binary Octave package outside tracked source folders.
    %   archive = build_pkg(out_dir, mex_file)
    %   Inputs: output directory and an already built MEX gateway filename.
    %   Output: absolute path of the compressed package archive.
    %   Errors: rejects output inside tracked source folders and missing input files.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    out_dir = external_directory(out_dir, root);
    assert(exist(mex_file, 'file') ~= 0, 'MEX file does not exist');
    metadata = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(metadata, 'Version: ([^\n]+)', 'tokens', 'once');
    name = ['ricemath-expmath-' version{1}];
    if ~exist(out_dir, 'dir')
        mkdir(out_dir);
    end
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    package = fullfile(stage, name);
    mkdir(package);
    inst = fullfile(package, 'inst');
    copyfile(fullfile(root, 'matlab', 'src'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_expmath_mex.' mexext()]));
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    [status, inventory] = system(['python3 -I "' fullfile(root, 'tools', 'matlab', ...
                                                          'gen_mex.py') '" --list']);
    assert(status == 0, 'cannot obtain the generated API inventory');
    names = strsplit(strtrim(inventory), '\n');
    fid = fopen(fullfile(package, 'INDEX'), 'w');
    assert(fid >= 0, 'cannot write package INDEX');
    close_index = onCleanup(@() fclose(fid));
    fprintf(fid, 'ricemath-expmath >> Experimental mathematics\nMathematics\n');
    for k = 1:numel(names)
        fprintf(fid, ' ricemath.expmath.%s\n', names{k});
    end
    clear close_index;
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, stage);
end

function out_dir = external_directory(out_dir, root)
    % EXTERNAL_DIRECTORY Resolve existing ancestors before creating anything.
    out_dir = make_absolute_filename(out_dir);
    % Reject parent traversal before fullfile can collapse unresolved components.
    assert(~any(strcmp(strsplit(out_dir, filesep()), '..')), ...
           'package output must be outside the checkout');
    ancestor = out_dir;
    suffix = '';
    while ~exist(ancestor, 'dir')
        [parent, leaf] = fileparts(ancestor);
        assert(~strcmp(parent, ancestor), 'cannot resolve output directory');
        suffix = fullfile(leaf, suffix);
        ancestor = parent;
    end
    out_dir = fullfile(canonicalize_file_name(ancestor), suffix);
    root = canonicalize_file_name(root);
    % target/ is ignored build output; canonical paths still reject escapes.
    target = fullfile(root, 'target');
    in_target = strncmp(out_dir, [target filesep()], numel(target) + 1);
    in_checkout = strcmp(out_dir, root) || ...
                  strncmp(out_dir, [root filesep()], numel(root) + 1);
    assert(~in_checkout || in_target, ...
           'package output must be outside the checkout');
end
