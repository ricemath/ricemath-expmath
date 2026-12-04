function [coeffs, err] = find_poly(x, max_coeff, max_iter, coeffs_len, varargin)
% FIND_POLY Find an integer polynomial with the given root.
%   coeffs = ricemath.expmath.find_poly(x, max_coeff, max_iter, coeffs_len)
%
%   Inputs:
%     varargin  optional struct of explicit C buffer lengths
%     x  double, unitless real (real vector or scalar)
%     max_coeff  int64, unitless integer (real vector or scalar)
%     max_iter  uint32, unitless integer (real vector or scalar)
%     coeffs_len  uint64, unitless integer (real vector or scalar)
%   Outputs:
%     coeffs  array of the input shape, class of the C output; buffers are column vectors, matrices row-major
%     err  [] on success; C status and detail in the two-output error form
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        coeffs = ricemath_expmath_call('find_poly', x, max_coeff, max_iter, coeffs_len, varargin{:});
    else
        [coeffs, err] = ricemath_expmath_call('find_poly', x, max_coeff, max_iter, coeffs_len, varargin{:});
    end
end
