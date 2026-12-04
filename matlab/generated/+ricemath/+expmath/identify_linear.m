function coeffs = identify_linear(x, basis, max_coeff, max_iter)
% IDENTIFY_LINEAR Find an integer relation between x and the caller basis.
%   coeffs = ricemath.expmath.identify_linear(x, basis, max_coeff, max_iter)
%
%   Inputs:
%     x  double, unitless real (real vector or scalar; lengths count entries)
%     basis  double, unitless real (real vector or scalar; lengths count entries)
%     max_coeff  int64, unitless integer (real vector or scalar; lengths count entries)
%     max_iter  uint32, unitless integer (real vector or scalar; lengths count entries)
%   Outputs:
%     coeffs  array of the input shape, class of the C output
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    coeffs = ricemath_expmath_call('identify_linear', x, basis, max_coeff, max_iter);
end
