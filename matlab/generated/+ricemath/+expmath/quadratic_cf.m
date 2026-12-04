function [result, err] = quadratic_cf(p, q, d)
% QUADRATIC_CF Expand a quadratic irrational, returning prefix and period lengths.
%   result = ricemath.expmath.quadratic_cf(p, q, d)
%
%   Inputs:
%     p  int64, unitless integer (real vector or scalar)
%     q  int64, unitless integer (real vector or scalar)
%     d  uint64, unitless integer (real vector or scalar)
%   Outputs:
%     result  struct with fields terms, out_k, out_period; buffers are column vectors, matrices row-major
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_expmath_call('quadratic_cf', p, q, d);
    else
        [result, err] = ricemath_expmath_call('quadratic_cf', p, q, d);
    end
end
