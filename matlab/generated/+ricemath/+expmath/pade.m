function [result, err] = pade(c, num_len, den_len)
% PADE Build a Pade approximant with denominator constant coefficient one.
%   result = ricemath.expmath.pade(c, num_len, den_len)
%
%   Inputs:
%     c  double, unitless real (real vector or scalar)
%     num_len  uint64, unitless integer (real vector or scalar)
%     den_len  uint64, unitless integer (real vector or scalar)
%   Outputs:
%     result  struct with fields num, den; buffers are column vectors, matrices row-major
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_expmath_call('pade', c, num_len, den_len);
    else
        [result, err] = ricemath_expmath_call('pade', c, num_len, den_len);
    end
end
