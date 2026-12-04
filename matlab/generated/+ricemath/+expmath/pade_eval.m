function [out, err] = pade_eval(num, den, x, varargin)
% PADE_EVAL Evaluate the rational function given by numerator and denominator coefficients.
%   out = ricemath.expmath.pade_eval(num, den, x)
%
%   Inputs:
%     varargin  optional struct of explicit C buffer lengths
%     num  double, unitless real (real vector or scalar)
%     den  double, unitless real (real vector or scalar)
%     x  double, unitless real (real vector or scalar)
%   Outputs:
%     out  array of the input shape, class of the C output; buffers are column vectors, matrices row-major
%     err  [] on success; C status and detail in the two-output error form
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        out = ricemath_expmath_call('pade_eval', num, den, x, varargin{:});
    else
        [out, err] = ricemath_expmath_call('pade_eval', num, den, x, varargin{:});
    end
end
