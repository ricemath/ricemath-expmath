function [result, err] = pslq(x, max_coeff, max_iter, varargin)
% PSLQ Find an integer relation, returning the iteration count.
%   result = ricemath.expmath.pslq(x, max_coeff, max_iter)
%
%   Inputs:
%     varargin  optional struct of explicit C buffer lengths
%     x  double, unitless real (real vector or scalar)
%     max_coeff  int64, unitless integer (real vector or scalar)
%     max_iter  uint32, unitless integer (real vector or scalar)
%   Outputs:
%     result  struct with fields rel, out; buffers are column vectors, matrices row-major
%     err  [] on success; C status and detail in the two-output error form
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_expmath_call('pslq', x, max_coeff, max_iter, varargin{:});
    else
        [result, err] = ricemath_expmath_call('pslq', x, max_coeff, max_iter, varargin{:});
    end
end
