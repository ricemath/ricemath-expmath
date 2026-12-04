function test_part1()
    % TEST_PART1 Part-one tests of the MEX gateway; run them with run_tests.
    %   test_part1()
    %
    %   Outputs:
    %     none
    %   Errors:
    %     none
    %
    %   Copyright (c) 2026 Kevin J. Rice
    test(mfilename('fullpath'));
end

%!test
%! % Expected bits are the IEEE 754 binary64 encodings of the Rust constants
%! % E and PI (std::f64::consts); the Rust core returns the same bits.
%! e = ricemath.expmath.constant(1);
%! pi_value = ricemath.expmath.constant(0);
%! assert(typecast(e, 'uint64'), uint64(hex2dec('4005BF0A')) * uint64(2 ^ 32) ...
%!        + uint64(hex2dec('8B145769')));
%! assert(typecast(pi_value, 'uint64'), uint64(hex2dec('400921FB')) * uint64(2 ^ 32) ...
%!        + uint64(hex2dec('54442D18')));

%!test
%! % Pell: the smallest solution of x^2 - 61 y^2 = 1 (exact integers).
%! r = ricemath.expmath.pell(61);
%! assert(class(r.out_x), 'uint64');
%! assert(r.out_x, uint64(1766319049));
%! assert(r.out_y, uint64(226153980));

%!test
%! % The nearest fraction of 1/2 with denominator at most 10 is 1/2.
%! r = ricemath.expmath.best_rational(0.5, 10);
%! assert(r.out_p, int64(1));
%! assert(r.out_q, uint32(2));

%!test
%! % Broadcast keeps the input shape; a scalar stretches.
%! r = ricemath.expmath.best_rational([0.5, 0.25; 0.75, 1], 10);
%! assert(size(r.out_p), [2, 2]);
%! assert(size(r.out_q), [2, 2]);
%! assert(r.out_q(1, 2), uint32(4));
%! s = ricemath.expmath.constant(zeros(3, 1));
%! assert(size(s), [3, 1]);

%!test
%! % A single input gives single results through the _f32 export.
%! assert(class(ricemath.expmath.constant(single(0))), 'single');
%! assert(class(ricemath.expmath.constant(0)), 'double');

%!error id=ricemath:expmath:invalid_input ricemath.expmath.pell(-1)

%!error id=ricemath:expmath:invalid_input ricemath.expmath.constant(1.5)

%!test
%! % The version equals the one in Cargo.toml.
%! here = fileparts(mfilename('fullpath'));
%! text = fileread(fullfile(here, '..', '..', 'Cargo.toml'));
%! tok = regexp(text, '\nversion\s*=\s*"([^"]+)"', 'tokens', 'once');
%! assert(ricemath.expmath.version(), tok{1});

%!test
%! % Every bound function has a wrapper in the generated namespace folder.
%! here = fileparts(mfilename('fullpath'));
%! names = ricemath_expmath_mex('functions');
%! assert(numel(names) > 0);
%! for k = 1:numel(names)
%!   assert(exist(fullfile(here, '..', 'generated', '+ricemath', '+expmath', ...
%!                         [names{k} '.m']), 'file'), 2);
%! end
