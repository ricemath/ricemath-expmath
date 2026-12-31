function test_pkg(folder, mex_file)
    % TEST_PKG Build, install and exercise an isolated Octave package.
    %   Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        run_isolated();
        return
    end
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    archive = build_pkg(folder, mex_file);
    assert(exist(archive, 'file'), 2);
    unpacked = fullfile(folder, 'unpacked');
    untar(archive, unpacked);
    cargo = fileread(fullfile(root, 'Cargo.toml'));
    version = regexp(cargo, '\nversion = "([^"]+)"', 'tokens', 'once');
    package = fullfile(unpacked, ['ricemath-expmath-' version{1}]);
    metadata = fileread(fullfile(package, 'DESCRIPTION'));
    assert(~isempty(strfind(metadata, ['Version: ' version{1}])));
    for name = {'LICENSE-MIT', 'LICENSE-APACHE'}
        assert(fileread(fullfile(package, name{1})), fileread(fullfile(root, name{1})));
    end
    index = fileread(fullfile(package, 'INDEX'));
    wrappers = dir(fullfile(package, 'inst', '+ricemath', '+expmath', '*.m'));
    for k = 1:numel(wrappers)
        [unused, name] = fileparts(wrappers(k).name);
        assert(~isempty(strfind(index, ['ricemath.expmath.' name])));
    end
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

%!test
%! % Given output in a tracked folder, when staging, then it is rejected.
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! fail("build_pkg(fullfile(root, 'matlab', 'rejected'), '')", ...
%!      'package output must be outside the checkout');

%!test
%! % Given TMPDIR in target, when staging there, then the MEX check is reached.
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! fail("build_pkg(fullfile(root, 'target', 'sverif-tmp', 'package'), '')", ...
%!      'MEX file does not exist');

%!test
%! % Given a target-like source path, when staging, then it stays rejected.
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! fail("build_pkg(fullfile(root, 'target-other', 'package'), '')", ...
%!      'package output must be outside the checkout');

%!test
%! % Given parent traversal from target, when staging, then source stays rejected.
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! fail("build_pkg(fullfile(root, 'target', 'missing', '..', '..', 'matlab'), '')", ...
%!      'package output must be outside the checkout');

%!test
%! % Given a symlink into source, when staging below target, then it is rejected.
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! folder = tempname(fullfile(root, 'target'));
%! mkdir(folder);
%! cleanup = onCleanup(@() rmdir(folder, 's'));
%! link = fullfile(folder, 'source');
%! [status, message] = symlink(fullfile(root, 'matlab'), link);
%! assert(status == 0, message);
%! fail("build_pkg(fullfile(link, 'rejected'), '')", ...
%!      'package output must be outside the checkout');
