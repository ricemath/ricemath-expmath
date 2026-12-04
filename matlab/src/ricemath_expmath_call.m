function result = ricemath_expmath_call(name, varargin)
    % RICEMATH_EXPMATH_CALL Call one function of the MEX gateway.
    %   result = ricemath_expmath_call(name, x1, x2, ...)
    %
    %   Inputs:
    %     name  char row, the Rust function name
    %     x1... real numeric or logical arrays; they broadcast, scalars stretch
    %   Outputs:
    %     result  array of the input shape, or a struct with the C field names
    %   Errors:
    %     ricemath:expmath:<kind name> with the error detail text
    %     ricemath:expmath:invalid_input for a bad argument type
    %
    %   Copyright (c) 2026 Kevin J. Rice
    use_single = false;
    for k = 1:numel(varargin)
        x = varargin{k};
        if ~(isnumeric(x) || islogical(x)) || ~isreal(x)
            error('ricemath:expmath:invalid_input', 'inputs must be real numeric arrays');
        end
        use_single = use_single || isa(x, 'single');
        varargin{k} = double(x);
    end
    if use_single
        name = [name '_f32'];
    end
    result = ricemath_expmath_mex(name, varargin{:});
end
