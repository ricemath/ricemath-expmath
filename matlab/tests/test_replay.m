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
                      'pell_general_next farey_neighbors simplest_between best_rational rational_within']);
    seen = {};
    count = 0;
    differences = 0;
    ended = false;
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
            args = arguments_for(str2double(row{3}), slots(row{5}), strcmp(row{2}, 'f32'));
            fn = str2func(['ricemath.expmath.' name]);
            [r, e] = fn(args{:});
            if isempty(e)
                assert(str2double(row{7}), 0);
                assert(row{8}, '-');
                assert(result_bits(r), slots(row{6}));
            else
                assert(double(e.status), str2double(row{7}));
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
        assert(all(cellfun(@(s) ~isempty(regexp(s, '^[0-9a-f]{16}$', 'once')), parts)));
    end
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
        values = cellfun(@(s) decode(s, kind), raw(cursor:cursor + n - 1));
        if isempty(values) && lower(kind) == 'i'
            values = int64([]);
        end
        if use_single && lower(kind) == 'n'
            values = single(values);
        end
        args{j} = values;
        cursor = cursor + n;
    end
    args = public_args(f, args);
    % Integer-only arguments still select the f32 floating result export.
    if use_single && any(f == [0, 2, 3, 4, 5, 6, 7])
        % cf_value needs a floating precision selector supplied separately below.
        if f == 2
            args{1} = single(args{1});
        end
    end
end

function a = public_args(f, a)
    switch f
        case {3, 4}
            % Public wrappers use the same dimension-first order.
        case 5
            a = a([1, 3]);
        case 6
            a = a([1, 3]);
        case 7
            a = a([1, 4, 5]);
        case 8
            a = a([4, 1, 2]);
        case 9
            a = a([3, 4, 1]);
        case {10, 11, 12}
            a{2} = numel(a{1});
        case 13
            a = a([3, 1, 2]);
        case 15
            a = a([1, 4, 2, 3]);
        case {16, 18, 21}
            a = a(1:end - 1);
    end
end

function out = result_bits(value)
    out = {};
    if isstruct(value)
        fields = fieldnames(value);
        for k = 1:numel(fields)
            out = [out, result_bits(value.(fields{k}))];
        end
        return
    end
    for k = 1:numel(value)
        if isa(value, 'int64')
            bits = typecast(value(k), 'uint64');
        elseif isa(value, 'uint64')
            bits = value(k);
        else
            bits = typecast(double(value(k)), 'uint64');
        end
        out{end + 1} = lower(dec2hex(bits, 16));
    end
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
