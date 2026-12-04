function [result, err] = pell_general(n, c)
% PELL_GENERAL Write interleaved x,y pairs; `out_len` counts pairs; return the full count.
%   result = ricemath.expmath.pell_general(n, c)
%
%   Inputs:
%     n  uint64, unitless integer (real vector or scalar)
%     c  int64, unitless integer (real vector or scalar)
%   Outputs:
%     result  struct with fields out, out_count; buffers are column vectors, matrices row-major
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_expmath_call('pell_general', n, c);
    else
        [result, err] = ricemath_expmath_call('pell_general', n, c);
    end
end
