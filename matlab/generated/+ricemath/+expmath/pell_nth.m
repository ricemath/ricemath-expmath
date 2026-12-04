function [result, err] = pell_nth(n, k)
% PELL_NTH Call `pell_nth` with integer arguments at either precision.
%   result = ricemath.expmath.pell_nth(n, k)
%
%   Inputs:
%     n  uint64, unitless integer (scalar or array; arrays broadcast)
%     k  uint32, unitless integer (scalar or array; arrays broadcast)
%   Outputs:
%     result  struct with fields out_x, out_y
%     err  [] on success; C status and detail in the two-output error form
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_expmath_call('pell_nth', n, k);
    else
        [result, err] = ricemath_expmath_call('pell_nth', n, k);
    end
end
