function result = best_rational(x, max_den)
% BEST_RATIONAL Return the nearest fraction with bounded denominator.
%   result = ricemath.expmath.best_rational(x, max_den)
%
%   Inputs:
%     x  double, unitless real (scalar or array; arrays broadcast)
%     max_den  uint32, unitless integer (scalar or array; arrays broadcast)
%   Outputs:
%     result  struct with fields out_p, out_q
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    result = ricemath_expmath_call('best_rational', x, max_den);
end
