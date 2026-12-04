function [result, err] = best_rational(x, max_den)
% BEST_RATIONAL Return the nearest fraction with bounded denominator.
%   result = ricemath.expmath.best_rational(x, max_den)
%
%   Inputs:
%     x  double, unitless real (scalar or array; arrays broadcast)
%     max_den  uint32, unitless integer (scalar or array; arrays broadcast)
%   Outputs:
%     result  struct with fields out_p, out_q
%     err  [] on success; C status and detail in the two-output error form
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_expmath_call('best_rational', x, max_den);
    else
        [result, err] = ricemath_expmath_call('best_rational', x, max_den);
    end
end
