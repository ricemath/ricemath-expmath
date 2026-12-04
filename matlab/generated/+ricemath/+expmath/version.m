function v = version()
% VERSION Return the library version text.
%   v = ricemath.expmath.version()
%
%   Outputs:
%     v  char row, the version of the C library
%   Errors:
%     none
%
%   Copyright (c) 2026 Kevin J. Rice
    v = ricemath_expmath_call('version');
end
