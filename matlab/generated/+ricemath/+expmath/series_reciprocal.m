function [out, err] = series_reciprocal(f, out_len)
% SERIES_RECIPROCAL Compute truncated reciprocal series coefficients.
%   out = ricemath.expmath.series_reciprocal(f, out_len)
%
%   Inputs:
%     f  double, unitless real (real vector or scalar)
%     out_len  uint64, unitless integer (real vector or scalar)
%   Outputs:
%     out  array of the input shape, class of the C output; buffers are column vectors, matrices row-major
%   Errors:
%     ricemath:expmath:<kind name> with the error detail text; a single
%     input gives the _f32 export and single results.
%
%   Copyright (c) 2026 Kevin J. Rice
    if nargout < 2
        out = ricemath_expmath_call('series_reciprocal', f, out_len);
    else
        [out, err] = ricemath_expmath_call('series_reciprocal', f, out_len);
    end
end
