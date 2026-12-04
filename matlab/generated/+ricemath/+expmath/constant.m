function out = constant(c)
% CONSTANT Return a mathematical constant.
%   out = ricemath.expmath.constant(c)
%
%   Inputs:
%     c  int32, unitless integer (scalar or array; arrays broadcast)
%   Outputs:
%     out  class of the C output; buffers are column vectors
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_expmath_call('constant', c);
end
