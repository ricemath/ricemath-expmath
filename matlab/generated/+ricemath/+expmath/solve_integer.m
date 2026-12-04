function x = solve_integer(a, cols, b)
% SOLVE_INTEGER Call integer matrix `solve_integer`.
%   x = ricemath.expmath.solve_integer(a, cols, b)
%
%   Inputs:
%     a  int64, unitless integer (real vector or scalar; lengths count entries)
%     cols  uint64, unitless integer (real vector or scalar; lengths count entries)
%     b  int64, unitless integer (real vector or scalar; lengths count entries)
%   Outputs:
%     x  array of the input shape, class of the C output
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    x = ricemath_expmath_call('solve_integer', a, cols, b);
end
