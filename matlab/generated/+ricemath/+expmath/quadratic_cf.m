function [result, err] = quadratic_cf(p, q, d, varargin)
% QUADRATIC_CF Expand a quadratic irrational, returning prefix and period lengths.
%   result = ricemath.expmath.quadratic_cf(p, q, d)
%
%   Inputs:
%     varargin  optional struct of explicit C buffer lengths
%     p  int64, unitless integer (real vector or scalar)
%     q  int64, unitless integer (real vector or scalar)
%     d  uint64, unitless integer (real vector or scalar)
%   Outputs:
%     result  struct with fields terms, out_k, out_period; buffers are column vectors, matrices row-major
%     err  [] on success; C status and detail in the two-output error form
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_expmath_call('quadratic_cf', p, q, d, varargin{:});
    else
        [result, err] = ricemath_expmath_call('quadratic_cf', p, q, d, varargin{:});
    end
end
