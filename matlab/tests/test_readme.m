% The example of matlab/README.md runs and gives the output of the page.
setup_paths;
txt = fileread(fullfile(matlab_dir, 'README.md'));
check_(~isempty(strfind(txt, '<!-- user-page -->')), 'the mark of the user page is missing');
code = regexp(txt, '```matlab\n(.*?)```\n\s*```output\n(.*?)```', 'tokens');
check_(~isempty(code), 'no example with output');
for q = 1:numel(code)
  got = evalc(code{q}{1});
  check_(strcmp(strtrim(got), strtrim(code{q}{2})), sprintf('example %d: got\n%s\nwant\n%s', q, got, code{q}{2}));
end
printf('ok test_readme (%d examples)\n', numel(code));
