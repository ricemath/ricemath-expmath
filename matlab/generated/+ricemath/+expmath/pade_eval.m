function [out, err] = pade_eval(num, den, x)
% PADE_EVAL Evaluate the rational function given by numerator and denominator coefficients.
%   out = ricemath.expmath.pade_eval(num, den, x)
%
%   Inputs:
%     num  double, unitless real (real vector or scalar)
%     den  double, unitless real (real vector or scalar)
%     x  double, unitless real (real vector or scalar)
%   Outputs:
%     out  array of the input shape, class of the C output; buffers are column vectors, matrices row-major
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        out = ricemath_expmath_call('pade_eval', num, den, x);
    else
        [out, err] = ricemath_expmath_call('pade_eval', num, den, x);
    end
end
