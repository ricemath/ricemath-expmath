function out = cf_value(terms)
% CF_VALUE Evaluate continued fraction terms.
%   out = ricemath.expmath.cf_value(terms)
%
%   Inputs:
%     terms  int64, unitless integer (real vector or scalar; lengths count entries)
%   Outputs:
%     out  array of the input shape, class of the C output
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_expmath_call('cf_value', terms);
end
