function [result, err] = pell_general_next(n, x, y)
% PELL_GENERAL_NEXT Call `pell_general_next` with integer arguments at either precision.
%   result = ricemath.expmath.pell_general_next(n, x, y)
%
%   Inputs:
%     n  uint64, unitless integer (scalar or array; arrays broadcast)
%     x  uint64, unitless integer (scalar or array; arrays broadcast)
%     y  uint64, unitless integer (scalar or array; arrays broadcast)
%   Outputs:
%     result  struct with fields out_x, out_y
%     err  [] on success; C status and detail in the two-output error form
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_expmath_call('pell_general_next', n, x, y);
    else
        [result, err] = ricemath_expmath_call('pell_general_next', n, x, y);
    end
end
