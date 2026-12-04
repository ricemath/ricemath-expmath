function test_shapes()
    % TEST_SHAPES Slice and buffer contracts; run with run_tests.
    %   test_shapes()
    %   Outputs: none
    %   Errors: none
    %   Copyright (c) 2026 Kevin J. Rice
    test(mfilename('fullpath'));
end

%!test
%! % Expected values and float bits checked in one direct run of the Rust functions.
%! r = ricemath.expmath.cf_terms(1.5, 8);
%! assert(r.terms, int64([1; 2]));
%! assert(r.out_n, uint64(2));
%! assert(r.out_complete, int32(1));
%! r = ricemath.expmath.convergents([1, 2]);
%! assert(r.p, int64([1; 3]));
%! assert(r.q, int64([1; 2]));
%! assert(typecast(ricemath.expmath.cf_value([1, 2]), 'uint64'), typecast(1.5, 'uint64'));
%! r = ricemath.expmath.lll_reduce([1, 0, 0, 1], 2);
%! assert(r.basis, int64([1; 0; 0; 1]));
%! assert(r.out, uint32(0));
%! r = ricemath.expmath.hermite_normal_form([1, 0, 0, 1], 2);
%! assert(r.a, int64([1; 0; 0; 1]));
%! assert(r.out, uint64(2));
%! r = ricemath.expmath.smith_normal_form([1, 0, 0, 1], 2);
%! assert(r.diag, int64([1; 1]));
%! assert(r.out, uint64(2));
%! r = ricemath.expmath.integer_kernel([1, 0], 2);
%! assert(r.kernel, int64([0; 1]));
%! assert(r.out, uint64(1));
%! assert(ricemath.expmath.solve_integer([1, 0, 0, 1], 2, [3, 4]), int64([3; 4]));
%! r = ricemath.expmath.pade([1, 1, 0.5], 2, 2);
%! assert(typecast(r.num, 'uint64'), typecast([1; 0.5], 'uint64'));
%! assert(typecast(r.den, 'uint64'), typecast([1; -0.5], 'uint64'));
%! assert(typecast(ricemath.expmath.pade_eval([1, 0.5], [1, -0.5], 0), 'uint64'), ...
%!        typecast(1.0, 'uint64'));
%! assert(typecast(ricemath.expmath.series_reciprocal([1, -1, 0], 3), 'uint64'), ...
%!        typecast([1; 1; 1], 'uint64'));
%! assert(typecast(ricemath.expmath.series_exp([0, 1, 0], 3), 'uint64'), ...
%!        typecast([1; 1; 0.5], 'uint64'));
%! assert(typecast(ricemath.expmath.series_log([1, 1, 0], 3), 'uint64'), ...
%!        typecast([0; 1; -0.5], 'uint64'));
%! r = ricemath.expmath.pslq([0, 1], 10, 100);
%! assert(r.rel, int64([1; 0]));
%! assert(r.out, uint32(0));
%! assert(ricemath.expmath.find_poly(2, 10, 100, 2), int64([-2; 1]));
%! assert(ricemath.expmath.identify_linear(2, 1, 10, 100), int64([1; -2]));
%! r = ricemath.expmath.sqrt_cf(7);
%! assert(r.terms, uint64([1; 1; 1; 4]));
%! assert(r.out_a0, uint64(2));
%! assert(r.out_period, uint64(4));
%! r = ricemath.expmath.quadratic_cf(0, 1, 2);
%! assert(r.terms, int64([1; 2]));
%! assert(r.out_k, uint64(1));
%! assert(r.out_period, uint64(1));
%! r = ricemath.expmath.pell_general(2, 1);
%! assert(r.out, uint64([3; 2]));
%! assert(r.out_count, uint64(1));
%!error id=ricemath:expmath:invalid_input ricemath.expmath.lll_reduce([1, 2, 3], 2)
%!test
%! % Empty and truncated buffers are legal where supported; slices never broadcast.
%! r = ricemath.expmath.cf_terms(1.5, 1);
%! assert(r.terms, int64(1));
%! assert(r.out_complete, int32(0));
%! r = ricemath.expmath.sqrt_cf(4);
%! assert(isempty(r.terms));
%! r = ricemath.expmath.convergents(int64(2 ^ 53) + int64(1));
%! assert(r.p, int64(2 ^ 53) + int64(1));
%! r = ricemath.expmath.pade(single([1, 1, 0.5]), 2, 2);
%! assert(typecast(r.num, 'uint32'), typecast(single([1; 0.5]), 'uint32'));
%! assert(typecast(ricemath.expmath.series_exp(single([0, 1, 0]), 3), 'uint32'), ...
%!        typecast(single([1; 1; 0.5]), 'uint32'));
%!error id=ricemath:expmath:invalid_input ricemath.expmath.cf_value(ones(2))
%!error id=ricemath:expmath:invalid_input ricemath.expmath.series_exp([0, 1], 3)
%!error id=ricemath:expmath:invalid_input ricemath.expmath.cf_value(1.5)
%!error id=ricemath:expmath:invalid_input ricemath.expmath.convergents([])

%!error id=ricemath:expmath:invalid_input ricemath.expmath.cf_terms(1.5, sparse(2))
%!error id=ricemath:expmath:invalid_input ricemath.expmath.cf_terms(1.5, -1)
%!error id=ricemath:expmath:invalid_input ricemath.expmath.cf_terms(1.5, 1.5)

%!test
%! % Given a vector, when an override exceeds its storage, then reject before C.
%! cases = {
%!   'convergents', {[1, 2], struct('terms_len', 3)};
%!   'cf_value', {[1, 2], struct('terms_len', 3)};
%!   'lll_reduce', {[1, 0, 0, 1], 2, struct('basis_len', 6)};
%!   'hermite_normal_form', {[1, 0, 0, 1], 2, struct('a_len', 6)};
%!   'smith_normal_form', {[1, 0, 0, 1], 2, struct('a_len', 6)};
%!   'integer_kernel', {[1, 0], 2, struct('a_len', 4)};
%!   'solve_integer', {[1, 0, 0, 1], 2, [3, 4], struct('b_len', 3)};
%!   'pade', {[1, 1, 0.5], 2, 2, struct('c_len', 4)};
%!   'pade_eval', {[1, 0.5], [1, -0.5], 0, struct('num_len', 3)};
%!   'series_reciprocal', {[1, -1, 0], 3, struct('f_len', 4)};
%!   'series_exp', {[0, 1, 0], 3, struct('f_len', 4)};
%!   'series_log', {[1, 1, 0], 3, struct('f_len', 4)};
%!   'pslq', {[0, 1], 10, 100, struct('x_len', 3)};
%!   'identify_linear', {2, 1, 10, 100, struct('basis_len', 2)};
%!   'cf_terms', {1.5, -1};
%!   'find_poly', {2, 10, 100, -1};
%!   'sqrt_cf', {7, struct('terms_len', -1)};
%!   'quadratic_cf', {0, 1, 2, struct('terms_len', -1)};
%!   'pell_general', {2, 1, struct('out_len', -1)};
%! };
%! for k = 1:rows(cases)
%!   fn = str2func(['ricemath.expmath.' cases{k, 1}]);
%!   try
%!     fn(cases{k, 2}{:});
%!     error('test:missing', 'expected length rejection for %s', cases{k, 1});
%!   catch ex
%!     assert(ex.identifier, 'ricemath:expmath:invalid_input');
%!   end
%! end

%!test
%! % Given a prefix length, when it fits storage, then use only that prefix.
%! r = ricemath.expmath.convergents([1, 2, 3], struct('terms_len', 2));
%! assert(r.p, int64([1; 3]));
%! assert(r.q, int64([1; 2]));
%! % Given empty storage accepted by Rust, when called, then return a column.
%! r = ricemath.expmath.cf_terms(1.5, 0);
%! assert(size(r.terms), [0, 1]);
%! assert(r.out_n, uint64(0));
%! assert(r.out_complete, int32(0));
%! r = ricemath.expmath.sqrt_cf(7, struct('terms_len', 0));
%! assert(size(r.terms), [0, 1]);
%! assert(r.out_period, uint64(4));
