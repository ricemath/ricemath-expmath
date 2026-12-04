function [x, err] = solve_integer(a, cols, b)
% SOLVE_INTEGER Call integer matrix `solve_integer`.
%   x = ricemath.expmath.solve_integer(a, cols, b)
%
%   Inputs:
%     a  int64, unitless integer (real vector or scalar)
%     cols  uint64, unitless integer (real vector or scalar)
%     b  int64, unitless integer (real vector or scalar)
%   Outputs:
%     x  array of the input shape, class of the C output; buffers are column vectors, matrices row-major
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        x = ricemath_expmath_call('solve_integer', a, cols, b);
    else
        [x, err] = ricemath_expmath_call('solve_integer', a, cols, b);
    end
end
