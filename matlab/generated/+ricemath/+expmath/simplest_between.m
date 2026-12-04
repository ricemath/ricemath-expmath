function [result, err] = simplest_between(p1, q1, p2, q2)
% SIMPLEST_BETWEEN Call `simplest_between` with integer arguments at either precision.
%   result = ricemath.expmath.simplest_between(p1, q1, p2, q2)
%
%   Inputs:
%     p1  int64, unitless integer (scalar or array; arrays broadcast)
%     q1  uint32, unitless integer (scalar or array; arrays broadcast)
%     p2  int64, unitless integer (scalar or array; arrays broadcast)
%     q2  uint32, unitless integer (scalar or array; arrays broadcast)
%   Outputs:
%     result  struct with fields out_p, out_q
%     err  [] on success; C status and detail in the two-output error form
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_expmath_call('simplest_between', p1, q1, p2, q2);
    else
        [result, err] = ricemath_expmath_call('simplest_between', p1, q1, p2, q2);
    end
end
