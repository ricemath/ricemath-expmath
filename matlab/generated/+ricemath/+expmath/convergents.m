function [result, err] = convergents(terms)
% CONVERGENTS Compute integer convergents.
%   result = ricemath.expmath.convergents(terms)
%
%   Inputs:
%     terms  int64, unitless integer (real vector or scalar)
%   Outputs:
%     result  struct with fields p, q; buffers are column vectors, matrices row-major
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_expmath_call('convergents', terms);
    else
        [result, err] = ricemath_expmath_call('convergents', terms);
    end
end
