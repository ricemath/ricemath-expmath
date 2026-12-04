function [result, err] = lll_reduce(basis, dim)
% LLL_REDUCE Read and reduce an integer basis in place, returning the swap count.
%   result = ricemath.expmath.lll_reduce(basis, dim)
%
%   Inputs:
%     basis  int64, unitless integer (real vector or scalar)
%     dim  uint64, unitless integer (real vector or scalar)
%   Outputs:
%     result  struct with fields basis, out; buffers are column vectors, matrices row-major
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_expmath_call('lll_reduce', basis, dim);
    else
        [result, err] = ricemath_expmath_call('lll_reduce', basis, dim);
    end
end
