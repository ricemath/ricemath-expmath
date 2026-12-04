function [result, err] = rational_within(x, tol)
% RATIONAL_WITHIN Return the fraction of smallest denominator within tolerance.
%   result = ricemath.expmath.rational_within(x, tol)
%
%   Inputs:
%     x  double, unitless real (scalar or array; arrays broadcast)
%     tol  double, unitless real (scalar or array; arrays broadcast)
%   Outputs:
%     result  struct with fields out_p, out_q
%     err  [] on success; C status and detail in the two-output error form
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_expmath_call('rational_within', x, tol);
    else
        [result, err] = ricemath_expmath_call('rational_within', x, tol);
    end
end
