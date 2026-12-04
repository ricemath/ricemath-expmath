function [out, err] = cf_value(terms, varargin)
% CF_VALUE Evaluate continued fraction terms.
%   out = ricemath.expmath.cf_value(terms)
%
%   Inputs:
%     varargin  optional struct of explicit C buffer lengths
%     terms  int64, unitless integer (real vector or scalar)
%   Outputs:
%     out  array of the input shape, class of the C output; buffers are column vectors, matrices row-major
%     err  [] on success; C status and detail in the two-output error form
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        out = ricemath_expmath_call('cf_value', terms, varargin{:});
    else
        [out, err] = ricemath_expmath_call('cf_value', terms, varargin{:});
    end
end
