function [result, err] = pell_general(n, c, varargin)
% PELL_GENERAL Write interleaved x,y pairs; `out_len` counts pairs; return the full count.
%   result = ricemath.expmath.pell_general(n, c)
%
%   Inputs:
%     varargin  optional struct of explicit C buffer lengths
%     n  uint64, unitless integer (real vector or scalar)
%     c  int64, unitless integer (real vector or scalar)
%   Outputs:
%     result  struct with fields out, out_count; buffers are column vectors, matrices row-major
%     err  [] on success; C status and detail in the two-output error form
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_expmath_call('pell_general', n, c, varargin{:});
    else
        [result, err] = ricemath_expmath_call('pell_general', n, c, varargin{:});
    end
end
