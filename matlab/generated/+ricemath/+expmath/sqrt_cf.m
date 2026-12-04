function [result, err] = sqrt_cf(n, varargin)
% SQRT_CF Return the integer part and period of sqrt(n), writing at most one period.
%   result = ricemath.expmath.sqrt_cf(n)
%
%   Inputs:
%     varargin  optional struct of explicit C buffer lengths
%     n  uint64, unitless integer (real vector or scalar)
%   Outputs:
%     result  struct with fields terms, out_a0, out_period; buffers are column vectors, matrices row-major
%     err  [] on success; C status and detail in the two-output error form
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_expmath_call('sqrt_cf', n, varargin{:});
    else
        [result, err] = ricemath_expmath_call('sqrt_cf', n, varargin{:});
    end
end
