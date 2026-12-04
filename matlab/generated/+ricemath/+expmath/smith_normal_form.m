function [result, err] = smith_normal_form(a, cols)
% SMITH_NORMAL_FORM Call integer matrix `smith_normal_form`.
%   result = ricemath.expmath.smith_normal_form(a, cols)
%
%   Inputs:
%     a  int64, unitless integer (real vector or scalar)
%     cols  uint64, unitless integer (real vector or scalar)
%   Outputs:
%     result  struct with fields a, diag, out; buffers are column vectors, matrices row-major
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_expmath_call('smith_normal_form', a, cols);
    else
        [result, err] = ricemath_expmath_call('smith_normal_form', a, cols);
    end
end
