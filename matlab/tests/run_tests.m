function failures = run_tests()
    % RUN_TESTS Run the %!test blocks of every test_*.m file and count failures.
    %   failures = run_tests()
    %
    %   Outputs:
    %     failures  double, the number of failed tests (0 when all pass)
    %   Errors:
    %     none
    %
    %   Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    saved_path = path();
    cleanup = onCleanup(@() path(saved_path));
    addpath(fullfile(here, '..', 'pkg'));
    files = dir(fullfile(here, 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        [passed, total] = test(fullfile(here, files(k).name), 'quiet');
        printf('%s: %d of %d passed\n', files(k).name, passed, total);
        failures = failures + (total - passed);
    end
end
