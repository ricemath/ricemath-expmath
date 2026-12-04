function out = pade_eval(num, den, x)
% PADE_EVAL Evaluate the rational function given by numerator and denominator coefficients.
%   out = ricemath.expmath.pade_eval(num, den, x)
%
%   Inputs:
%     num  double, unitless real (real vector or scalar; lengths count entries)
%     den  double, unitless real (real vector or scalar; lengths count entries)
%     x  double, unitless real (real vector or scalar; lengths count entries)
%   Outputs:
%     out  array of the input shape, class of the C output
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_expmath_call('pade_eval', num, den, x);
end
