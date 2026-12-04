function [result, err] = cf_terms(x, terms_len)
% CF_TERMS Expand a float into continued fraction terms.
%   result = ricemath.expmath.cf_terms(x, terms_len)
%
%   Inputs:
%     x  double, unitless real (real vector or scalar)
%     terms_len  uint64, unitless integer (real vector or scalar)
%   Outputs:
%     result  struct with fields terms, out_n, out_complete; buffers are column vectors, matrices row-major
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_expmath_call('cf_terms', x, terms_len);
    else
        [result, err] = ricemath_expmath_call('cf_terms', x, terms_len);
    end
end
