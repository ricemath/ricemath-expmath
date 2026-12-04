function [result, err] = hermite_normal_form(a, cols, varargin)
% HERMITE_NORMAL_FORM Call integer matrix `hermite_normal_form`.
%   result = ricemath.expmath.hermite_normal_form(a, cols)
%
%   Inputs:
%     varargin  optional struct of explicit C buffer lengths
%     a  int64, unitless integer (real vector or scalar)
%     cols  uint64, unitless integer (real vector or scalar)
%   Outputs:
%     result  struct with fields a, out; buffers are column vectors, matrices row-major
%     err  [] on success; C status and detail in the two-output error form
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_expmath_call('hermite_normal_form', a, cols, varargin{:});
    else
        [result, err] = ricemath_expmath_call('hermite_normal_form', a, cols, varargin{:});
    end
end
