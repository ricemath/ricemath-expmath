function [x, err] = solve_integer(a, cols, b, varargin)
% SOLVE_INTEGER Call integer matrix `solve_integer`.
%   x = ricemath.expmath.solve_integer(a, cols, b)
%
%   Inputs:
%     varargin  optional struct of explicit C buffer lengths
%     a  int64, unitless integer (real vector or scalar)
%     cols  uint64, unitless integer (real vector or scalar)
%     b  int64, unitless integer (real vector or scalar)
%   Outputs:
%     x  array of the input shape, class of the C output; buffers are column vectors, matrices row-major
%     err  [] on success; C status and detail in the two-output error form
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        x = ricemath_expmath_call('solve_integer', a, cols, b, varargin{:});
    else
        [x, err] = ricemath_expmath_call('solve_integer', a, cols, b, varargin{:});
    end
end
