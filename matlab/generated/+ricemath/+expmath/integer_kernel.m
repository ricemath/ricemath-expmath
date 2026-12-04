function [result, err] = integer_kernel(a, cols)
% INTEGER_KERNEL Call integer matrix `integer_kernel`.
%   result = ricemath.expmath.integer_kernel(a, cols)
%
%   Inputs:
%     a  int64, unitless integer (real vector or scalar)
%     cols  uint64, unitless integer (real vector or scalar)
%   Outputs:
%     result  struct with fields kernel, out; buffers are column vectors, matrices row-major
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_expmath_call('integer_kernel', a, cols);
    else
        [result, err] = ricemath_expmath_call('integer_kernel', a, cols);
    end
end
