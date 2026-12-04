function [result, err] = sqrt_cf(n)
% SQRT_CF Return the integer part and period of sqrt(n), writing at most one period.
%   result = ricemath.expmath.sqrt_cf(n)
%
%   Inputs:
%     n  uint64, unitless integer (real vector or scalar)
%   Outputs:
%     result  struct with fields terms, out_a0, out_period; buffers are column vectors, matrices row-major
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_expmath_call('sqrt_cf', n);
    else
        [result, err] = ricemath_expmath_call('sqrt_cf', n);
    end
end
