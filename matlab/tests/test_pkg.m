function test_pkg()
    % TEST_PKG Build, install and exercise an isolated Octave package.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    state.folder = tempname();
    state.path = path();
    [state.prefix, state.arch] = pkg('prefix');
    state.list = pkg('local_list');
    cleanup = onCleanup(@() restore_package(state));
    addpath(fullfile(root, 'matlab', 'pkg'));
    mex_file = which('ricemath_expmath_mex');
    archive = build_pkg(state.folder, mex_file);
    assert(exist(archive, 'file'), 2);
    pkg('prefix', fullfile(state.folder, 'install'), fullfile(state.folder, 'arch'));
    pkg('local_list', fullfile(state.folder, 'packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
           fileparts(mex_file));
    clear ricemath_expmath_mex ricemath_expmath_call;
    pkg('load', 'ricemath-expmath');
    assert(strncmp(which('ricemath_expmath_mex'), state.folder, numel(state.folder)));
    assert(strncmp(which('ricemath_expmath_call'), state.folder, numel(state.folder)));
    r = ricemath.expmath.best_rational(0.5, 10);
    assert(r.out_p, int64(1));
    assert(r.out_q, uint32(2));
    pkg('unload', 'ricemath-expmath');
    pkg('uninstall', '-local', 'ricemath-expmath');
end

function restore_package(state)
    % RESTORE_PACKAGE Restore interpreter state even after a failed assertion.
    clear ricemath_expmath_mex ricemath_expmath_call;
    path(state.path);
    pkg('prefix', state.prefix, state.arch);
    pkg('local_list', state.list);
    if exist(state.folder, 'dir')
        rmdir(state.folder, 's');
    end
end

%!test
%! % Given a MEX, when built and installed outside the tree, then pkg load works.
%! test_pkg();
