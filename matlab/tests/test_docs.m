function test_docs(document)
    % TEST_DOCS Check the example, its output and the complete API inventory.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
    block = regexp(document, '```matlab\n([\s\S]*?)```', 'tokens', 'once');
    assert(~isempty(block), 'missing MATLAB example block');
    assert(strcmp(block{1}, script), 'MATLAB example block differs from example.m');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    block = regexp(document, [marker '\s*```text\n([\s\S]*?)```'], 'tokens', 'once');
    assert(~isempty(block), 'missing expected output block');
    actual = evalc(script);
    expected_lines = strsplit(block{1}, '\n', 'collapsedelimiters', false);
    actual_lines = strsplit(actual, '\n', 'collapsedelimiters', false);
    common = min(numel(expected_lines), numel(actual_lines));
    for k = 1:common
        assert(strcmp(expected_lines{k}, actual_lines{k}), ...
               'example output line %d differs: expected "%s", got "%s"', ...
               k, expected_lines{k}, actual_lines{k});
    end
    assert(numel(expected_lines) == numel(actual_lines), ...
           'example output line %d differs: line count changed', common + 1);
    check_function_examples(document);
    names = ricemath_expmath_mex('functions');
    for k = 1:numel(names)
        assert(~isempty(strfind(document, ['ricemath.expmath.' names{k} '('])), ...
               'document missing function %s', names{k});
    end
end

function check_function_examples(document)
    % Run each marked example of the page and compare its printed output with the text block.
    pattern = '<!-- example (\w+) -->\n```matlab\n([\s\S]*?)```\n```text\n([\s\S]*?)```';
    found = regexp(document, pattern, 'tokens');
    assert(numel(found) >= 30, 'the page has too few marked examples');
    for k = 1:numel(found)
        actual = evalc(found{k}{2});
        assert(strcmp(actual, found{k}{3}), ...
               'example %s differs: expected "%s", got "%s"', ...
               found{k}{1}, found{k}{3}, actual);
    end
end

%!test
%! % Given the document, when checked, then script, output and API agree.
%! test_docs();

%!test
%! % Given an edited output line, when checked, then the diagnostic names its line.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! document = fileread(fullfile(root, 'docs', 'matlab.md'));
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! start = strfind(document, marker);
%! edited = [document(1:start - 1), ...
%!           strrep(document(start:end), 'pi: ', 'changed: ')];
%! try
%!     test_docs(edited);
%!     error('test:missing', 'output change was accepted');
%! catch ex
%!     assert(~isempty(strfind(ex.message, 'example output line 1 differs')));
%! end
