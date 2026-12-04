function [out, err] = constant(c)
% CONSTANT Return a mathematical constant.
%   out = ricemath.expmath.constant(c)
%
%   Inputs:
%     c  int32, unitless integer (scalar or array; arrays broadcast)
%   Outputs:
%     out  array of the input shape, class of the C output
%     err  [] on success; C status and detail in the two-output error form
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        out = ricemath_expmath_call('constant', c);
    else
        [out, err] = ricemath_expmath_call('constant', c);
    end
end
