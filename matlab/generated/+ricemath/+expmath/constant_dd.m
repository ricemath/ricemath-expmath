function [result, err] = constant_dd(c)
% CONSTANT_DD Return a double-double constant.
%   result = ricemath.expmath.constant_dd(c)
%
%   Inputs:
%     c  int32, unitless integer (scalar or array; arrays broadcast)
%   Outputs:
%     result  struct with fields out_hi, out_lo
%     err  [] on success; C status and detail in the two-output error form
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_expmath_call('constant_dd', c);
    else
        [result, err] = ricemath_expmath_call('constant_dd', c);
    end
end
