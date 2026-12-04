function [result, err] = convergents(terms, varargin)
% CONVERGENTS Compute integer convergents.
%   result = ricemath.expmath.convergents(terms)
%
%   Inputs:
%     varargin  optional struct of explicit C buffer lengths
%     terms  int64, unitless integer (real vector or scalar)
%   Outputs:
%     result  struct with fields p, q; buffers are column vectors, matrices row-major
%     err  [] on success; C status and detail in the two-output error form
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_expmath_call('convergents', terms, varargin{:});
    else
        [result, err] = ricemath_expmath_call('convergents', terms, varargin{:});
    end
end
