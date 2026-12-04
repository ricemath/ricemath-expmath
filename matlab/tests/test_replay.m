function test_replay()
    % TEST_REPLAY Replay the native ABI reference through public wrappers.
    %   Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_EXPMATH_RESULTS');
    assert(~isempty(path), 'RICEMATH_EXPMATH_RESULTS must name the native fixture results');
    lines = strsplit(strtrim(fileread(path)), '\n');
    names = strsplit(['cf_terms convergents cf_value lll_reduce hermite_normal_form ' ...
                      'smith_normal_form integer_kernel solve_integer pade pade_eval ' ...
                      'series_reciprocal series_exp series_log pslq find_poly identify_linear ' ...
                      'sqrt_cf pell quadratic_cf pell_negative pell_nth pell_general ' ...
                      'pell_general_next farey_neighbors simplest_between ' ...
                      'best_rational rational_within']);
    seen = {};
    count = 0;
    differences = 0;
    ended = false;
    last_key = '';
    args = {};
    expected_bits = uint64([]);
    for k = 1:numel(lines)
        assert(~ended, 'END must be last');
        row = strsplit(lines{k}, '\t');
        if strcmp(row{1}, 'S')
            continue
        end
        if strncmp(lines{k}, 'END ', 4)
            assert(count, str2double(lines{k}(5:end)));
            ended = true;
            continue
        end
        assert(numel(row), 8);
        assert(row{1}, 'R');
        name = names{str2double(row{3}) + 1};
        seen{end + 1} = name;
        count = count + 1;
        try
            key = [row{2} ':' row{3} ':' row{5} ':' row{6}];
            if ~strcmp(last_key, key)
                args = arguments_for(str2double(row{3}), slots(row{5}), strcmp(row{2}, 'f32'));
                expected_bits = hex_bits(slots(row{6}));
                last_key = key;
            end
            fn = str2func(['ricemath.expmath.' name]);
            [r, e] = fn(args{:});
            if isempty(e)
                assert(strcmp(row{7}, '0') && strcmp(row{8}, '-') && ...
                       isequal(result_bits(native_result(name, r, args)), expected_bits), ...
                       'status, field or result bits differ');
            else
                assert(double(e.status), c_status(name, row{8}, str2double(row{7})));
                assert(e.code, e.status);
                field = e.field;
                if isempty(field)
                    field = '-';
                end
                assert(field, row{8});
                assert(isempty(r));
            end
        catch ex
            differences = differences + 1;
            if differences <= 10
                fprintf('line %d %s (%s): %s\n', k, name, row{4}, ex.message);
            end
        end
    end
    assert(ended && count > 0);
    bound = ricemath_expmath_mex('functions');
    missing = setdiff(bound, unique(seen));
    assert(sort(missing), {'constant', 'constant_dd'});
    fprintf('MATLAB replay: %d rows, %d differences; missing: %s\n', ...
            count, differences, strjoin(missing, ', '));
    assert(differences, 0);
end

function parts = slots(text)
    if strcmp(text, '-')
        parts = {};
    else
        parts = strsplit(text, ',');
        assert(~isempty(regexp(text, '^[0-9a-f]{16}(,[0-9a-f]{16})*$', 'once')));
    end
end

function bits = hex_bits(parts)
    if isempty(parts)
        bits = uint64([]);
        return
    end
    digits = double(char(parts));
    digits = digits - 48 - 39 * (digits >= 97);
    high = digits(:, 1:8) * (16.^(7:-1:0))';
    low = digits(:, 9:16) * (16.^(7:-1:0))';
    bits = reshape(bitor(bitshift(uint64(high), 32), uint64(low)), 1, []);
end

function v = decode(hex, kind)
    bits = bitor(bitshift(uint64(hex2dec(hex(1:8))), 32), uint64(hex2dec(hex(9:16))));
    switch lower(kind)
        case 'i'
            v = typecast(bits, 'int64');
        case 'u'
            v = bits;
        otherwise
            v = typecast(bits, 'double');
    end
end

function args = arguments_for(f, raw, use_single)
    formats = {'nn', 'I', 'I', 'nI', 'nI', 'nnI', 'nnI', 'nnnII', ...
               'nnnN', 'nnNN', 'N', 'N', 'N', 'inN', 'ninn', 'ninN', ...
               'un', 'u', 'iiun', 'u', 'un', 'uin', 'uuu', 'inn', 'inin', 'nn', 'nn'};
    format = formats{f + 1};
    args = cell(1, numel(format));
    cursor = 1;
    for j = 1:numel(format)
        kind = format(j);
        n = 1;
        if kind ~= lower(kind)
            n = numel(raw) - cursor + 1;
            if f == 7 && j == 4
                n = n - decode(raw{2}, 'n');
            elseif f == 9 && j == 3
                n = decode(raw{2}, 'n');
            end
        end
        bits = hex_bits(raw(cursor:cursor + n - 1));
        if lower(kind) == 'i'
            values = typecast(bits, 'int64');
        elseif lower(kind) == 'u'
            values = bits;
        else
            values = typecast(bits, 'double');
            float_arg = (any(f == [0, 14, 15, 25]) && j == 1) || f == 26 || ...
                        (f == 8 && j == 4) || (f == 9 && j ~= 2) || ...
                        any(f == [10, 11, 12]) || (f == 13 && j == 3) || (f == 15 && j == 4);
            if use_single && float_arg
                values = single(values);
            end
        end
        args{j} = values;
        cursor = cursor + n;
    end
    args = public_args(f, args);
    if use_single && f == 2
        args{2} = struct('precision', 32);
    end
end

function a = public_args(f, a)
    switch f
        case {3, 4}
            a = a([2, 1]);
        case 5
            a{4} = struct('diag_len', a{2});
            a = a([3, 1, 4]);
        case 6
            a{4} = struct('kernel_len', a{2});
            a = a([3, 1, 4]);
        case 7
            a{6} = struct('x_len', a{3});
            a = a([4, 1, 5, 6]);
        case 8
            a{5} = struct('work_len', a{3});
            a = a([4, 1, 2, 5]);
        case 9
            a = a([3, 4, 1]);
        case {10, 11, 12}
            a{2} = numel(a{1});
        case 13
            a = a([3, 1, 2]);
        case 15
            a = a([1, 4, 2, 3]);
        case {16, 18}
            a{end} = struct('terms_len', a{end});
        case 21
            a{end} = struct('out_len', a{end});
    end
end

function status = c_status(name, field, core_status)
    status = core_status;
    if mod(core_status, 256) ~= 1
        return
    end
    persistent header
    if isempty(header)
        here = fileparts(mfilename('fullpath'));
        header = fileread(fullfile(here, '../../capi/include/ricemath_expmath.h'));
    end
    params = regexp(header, ['int32_t rm_expmath_' name '\(([^;]+)\);'], 'tokens', 'once');
    params = strsplit(params{1}, ', ');
    for k = 1:numel(params)
        if ~isempty(regexp(params{k}, ['[ *]' field '$'], 'once'))
            status = 1 + 256 * k;
            return
        end
    end
    error('test:field', 'unknown C error field');
end

function r = native_result(name, r, args)
    switch name
        case 'cf_terms'
            r = {double(r.out_n), double(r.out_complete), ...
                 [r.terms; zeros(args{2} - numel(r.terms), 1, 'int64')]};
        case {'lll_reduce', 'hermite_normal_form'}
            fields = fieldnames(r);
            r = {double(r.out), r.(fields{1})};
        case 'smith_normal_form'
            r = {double(r.out), r.diag, r.a};
        case 'integer_kernel'
            r = {double(r.out), [r.kernel; ...
                                 zeros(args{end}.kernel_len - numel(r.kernel), 1, 'int64')]};
        case 'pslq'
            r = {double(r.out), r.rel};
        case 'sqrt_cf'
            r = {r.out_a0, double(r.out_period), r.terms};
        case 'quadratic_cf'
            r = {double(r.out_k), double(r.out_period), r.terms};
        case 'pell_general'
            r = {double(r.out_count), r.out};
    end
end

function out = result_bits(value)
    out = uint64([]);
    if iscell(value)
        for k = 1:numel(value)
            out = [out, result_bits(value{k})];
        end
        return
    end
    if isstruct(value)
        fields = fieldnames(value);
        for k = 1:numel(fields)
            out = [out, result_bits(value.(fields{k}))];
        end
        return
    end
    if isa(value, 'int64')
        bits = typecast(value(:), 'uint64');
    elseif isa(value, 'uint64')
        bits = value(:);
    else
        bits = typecast(double(value(:)), 'uint64');
    end
    out = reshape(bits, 1, []);
end

%!test
%! test_replay();

%!test
%! old = getenv('RICEMATH_EXPMATH_RESULTS');
%! unwind_protect
%!     setenv('RICEMATH_EXPMATH_RESULTS', '');
%!     try
%!         test_replay();
%!         error('test:missing', 'expected unset variable error');
%!     catch ex
%!         assert(~isempty(strfind(ex.message, 'RICEMATH_EXPMATH_RESULTS')));
%!     end
%! unwind_protect_cleanup
%!     setenv('RICEMATH_EXPMATH_RESULTS', old);
%! end_unwind_protect
