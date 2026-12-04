function result = pade(c, num_len, den_len)
% PADE Build a Pade approximant with denominator constant coefficient one.
%   result = ricemath.expmath.pade(c, num_len, den_len)
%
%   Inputs:
%     c  double, unitless real (real vector or scalar; lengths count entries)
%     num_len  uint64, unitless integer (real vector or scalar; lengths count entries)
%     den_len  uint64, unitless integer (real vector or scalar; lengths count entries)
%   Outputs:
%     result  struct with fields num, den
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    result = ricemath_expmath_call('pade', c, num_len, den_len);
end
