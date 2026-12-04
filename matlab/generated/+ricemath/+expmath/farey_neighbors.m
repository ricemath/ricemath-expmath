function [result, err] = farey_neighbors(p, q, n)
% FAREY_NEIGHBORS Call `farey_neighbors` with integer arguments at either precision.
%   result = ricemath.expmath.farey_neighbors(p, q, n)
%
%   Inputs:
%     p  int64, unitless integer (scalar or array; arrays broadcast)
%     q  uint32, unitless integer (scalar or array; arrays broadcast)
%     n  uint32, unitless integer (scalar or array; arrays broadcast)
%   Outputs:
%     result  struct with fields left_num, left_den, right_num, right_den
%     err  [] on success; C status and detail in the two-output error form
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        result = ricemath_expmath_call('farey_neighbors', p, q, n);
    else
        [result, err] = ricemath_expmath_call('farey_neighbors', p, q, n);
    end
end
