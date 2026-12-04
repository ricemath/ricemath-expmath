function [result, err] = cf_terms(x, terms_len, varargin)
% CF_TERMS Expand a float into continued fraction terms.
%   result = ricemath.expmath.cf_terms(x, terms_len)
%
%   Inputs:
%     varargin  optional struct of explicit C buffer lengths
%     x  double, unitless real (real vector or scalar)
%     terms_len  uint64, unitless integer (real vector or scalar)
%   Outputs:
%     result  struct with fields terms, out_n, out_complete; buffers are column vectors, matrices row-major
%     err  [] on success; C status and detail in the two-output error form
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_expmath_call('cf_terms', x, terms_len, varargin{:});
    else
        [result, err] = ricemath_expmath_call('cf_terms', x, terms_len, varargin{:});
    end
end
