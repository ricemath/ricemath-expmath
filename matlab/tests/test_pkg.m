function test_pkg(folder, mex_file)
    % TEST_PKG Build, install and exercise an isolated Octave package.
    %   Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        run_isolated();
        return
    end
    archive = build_pkg(folder, mex_file);
    assert(exist(archive, 'file'), 2);
    pkg('prefix', fullfile(folder, 'install'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('install', '-local', archive);
    pkg('load', 'ricemath-expmath');
    assert(strncmp(which('ricemath_expmath_mex'), folder, numel(folder)));
    assert(strncmp(which('ricemath_expmath_call'), folder, numel(folder)));
    r = ricemath.expmath.best_rational(0.5, 10);
    assert(r.out_p, int64(1));
    assert(r.out_q, uint32(2));
    pkg('unload', 'ricemath-expmath');
    pkg('uninstall', '-local', 'ricemath-expmath');
end

function run_isolated()
    % RUN_ISOLATED Keep all package state in a disposable interpreter.
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    folder = tempname();
    mkdir(folder);
    cleanup = onCleanup(@() rmdir(folder, 's'));
    quote = @(s) ['''' strrep(s, '''', '''''') ''''];
    expression = ['addpath(' quote(fullfile(root, 'matlab', 'pkg')) ',' ...
                  quote(fullfile(root, 'matlab', 'tests')) '); test_pkg(' ...
                  quote(folder) ',' quote(which('ricemath_expmath_mex')) ');'];
    % POSIX shell quoting protects paths as well as the nested Octave strings.
    shell_quote = @(s) ['''' strrep(s, '''', '''"''"''') ''''];
    command = ['octave --no-gui --no-window-system --norc --quiet --eval ' ...
               shell_quote(expression)];
    [status, output] = system(command);
    assert(status == 0, 'isolated package test failed: %s', output);
end

%!test
%! % Given a MEX, when built and installed outside the tree, then pkg load works.
%! test_pkg();
