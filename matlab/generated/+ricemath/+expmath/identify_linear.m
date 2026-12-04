function [coeffs, err] = identify_linear(x, basis, max_coeff, max_iter, varargin)
% IDENTIFY_LINEAR Find an integer relation between x and the caller basis.
%   coeffs = ricemath.expmath.identify_linear(x, basis, max_coeff, max_iter)
%
%   Inputs:
%     varargin  optional struct of explicit C buffer lengths
%     x  double, unitless real (real vector or scalar)
%     basis  double, unitless real (real vector or scalar)
%     max_coeff  int64, unitless integer (real vector or scalar)
%     max_iter  uint32, unitless integer (real vector or scalar)
%   Outputs:
%     coeffs  array of the input shape, class of the C output; buffers are column vectors, matrices row-major
%     err  [] on success; C status and detail in the two-output error form
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        coeffs = ricemath_expmath_call('identify_linear', x, basis, max_coeff, max_iter, varargin{:});
    else
        [coeffs, err] = ricemath_expmath_call('identify_linear', x, basis, max_coeff, max_iter, varargin{:});
    end
end
