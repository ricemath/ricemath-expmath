function [result, err] = pell_negative(n)
% PELL_NEGATIVE Call `pell_negative` with integer arguments at either precision.
%   result = ricemath.expmath.pell_negative(n)
%
%   Inputs:
%     n  uint64, unitless integer (scalar or array; arrays broadcast)
%   Outputs:
%     result  struct with fields out_x, out_y
%     err  [] on success; C status and detail in the two-output error form
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_expmath_call('pell_negative', n);
    else
        [result, err] = ricemath_expmath_call('pell_negative', n);
    end
end
