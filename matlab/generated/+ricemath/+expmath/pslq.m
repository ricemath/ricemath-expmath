function result = pslq(x, max_coeff, max_iter)
% PSLQ Find an integer relation, returning the iteration count.
%   result = ricemath.expmath.pslq(x, max_coeff, max_iter)
%
%   Inputs:
%     x  double, unitless real (real vector or scalar; lengths count entries)
%     max_coeff  int64, unitless integer (real vector or scalar; lengths count entries)
%     max_iter  uint32, unitless integer (real vector or scalar; lengths count entries)
%   Outputs:
%     result  struct with fields rel, out
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    result = ricemath_expmath_call('pslq', x, max_coeff, max_iter);
end
