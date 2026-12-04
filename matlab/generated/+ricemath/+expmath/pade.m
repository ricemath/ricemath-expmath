function [result, err] = pade(c, num_len, den_len, varargin)
% PADE Build a Pade approximant with denominator constant coefficient one.
%   result = ricemath.expmath.pade(c, num_len, den_len)
%
%   Inputs:
%     varargin  optional struct of explicit C buffer lengths
%     c  double, unitless real (real vector or scalar)
%     num_len  uint64, unitless integer (real vector or scalar)
%     den_len  uint64, unitless integer (real vector or scalar)
%   Outputs:
%     result  struct with fields num, den; buffers are column vectors, matrices row-major
%     err  [] on success; C status and detail in the two-output error form
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_expmath_call('pade', c, num_len, den_len, varargin{:});
    else
        [result, err] = ricemath_expmath_call('pade', c, num_len, den_len, varargin{:});
    end
end
