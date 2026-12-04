function test_errors()
    % TEST_ERRORS Both public output forms preserve core error details.
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given invalid input, both forms expose the Rust Display text and C detail.
%! [r, e] = ricemath.expmath.pell(uint64(4));
%! assert(isempty(r));
%! assert(e.status, int32(257));
%! assert(e.kind_name, 'invalid_input');
%! assert(e.field, 'n');
%! assert(e.reason, 'must not be a perfect square');
%! assert(e.message, ['invalid input n: ' e.reason]);
%! assert(sort(fieldnames(e)), sort({'status'; 'code'; 'kind_name'; 'message'; 'field'; 'reason'}));
%! try
%!     ricemath.expmath.pell(uint64(4));
%!     error('test:missing', 'expected core error');
%! catch ex
%!     assert(ex.identifier, 'ricemath:expmath:invalid_input');
%!     assert(ex.message, e.message);
%! end
%!test
%! % Given valid inputs without a value, both forms preserve the reason.
%! [r, e] = ricemath.expmath.pell(uint64(661));
%! assert(isempty(r));
%! assert(e.status, int32(2));
%! assert(e.kind_name, 'no_value');
%! assert(e.field, '');
%! assert(e.message, ['no value: ' e.reason]);
%! try
%!     ricemath.expmath.pell(uint64(661));
%!     error('test:missing', 'expected core error');
%! catch ex
%!     assert(ex.identifier, 'ricemath:expmath:no_value');
%!     assert(ex.message, e.message);
%! end
%! [r, e] = ricemath.expmath.pell(uint64(2));
%! assert(isempty(e));
%! assert(r.out_x, uint64(3));
%! assert(ricemath.expmath.constant(false), ricemath.expmath.constant(0));
%! [r, e] = ricemath.expmath.cf_value(int64([]));
%! assert(isempty(r) && isstruct(e));
%! [r, e] = ricemath.expmath.best_rational([0.5, NaN], 10);
%! assert(isempty(r) && isstruct(e));
