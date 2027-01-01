function missing = coverage_missing(matlab_dir, header_path)
% COVERAGE_MISSING  The functions of the C header that matlab_dir does not cover. A function is covered when
%   it has a .m file in +ricemath/+agn, or the gateway source calls it, or matlab/README.md names it with a reason
%   (a reason is any text that does not say "not written yet"). Its forms: _u and _propagate are in the
%   generated table, _with in the .m file.
  header = fileread(header_path);
  names = regexp(header, 'int32_t rm_agn_(\w+)\(', 'tokens');
  names = cellfun(@(c) c{1}, names, 'UniformOutput', false);
  check_(~isempty(names), 'no function found in the C header');
  readme = fileread(fullfile(matlab_dir, 'README.md'));
  gateway = fileread(fullfile(matlab_dir, 'src', 'ricemath_agn_mex.c'));
  table = fileread(fullfile(matlab_dir, 'generated', 'rm_table.h'));
  missing = {};
  for q = 1:numel(names)
    n = names{q};
    base = n; form = '';
    for sfx = {'_with', '_u', '_propagate', '_budget', '_batch'}
      s = sfx{1};
      if numel(n) > numel(s) && strcmp(n(end - numel(s) + 1:end), s) && any(strcmp(names, n(1:end - numel(s))))
        base = n(1:end - numel(s)); form = s; break;
      end
    end
    mfile = fullfile(matlab_dir, '+ricemath', '+agn', [base '.m']);
    named = regexp(readme, ['\| [^|\n]*`' n '`[^|\n]* \| ([^\n]+)'], 'tokens', 'once');
    if ~isempty(named) && isempty(strfind(lower(named{1}), 'not written yet')) && numel(strtrim(named{1})) > 10
      continue;
    end
    if strncmp(n, 'settings_', 9) && ~isempty(strfind(gateway, ['rm_agn_' n '('])), continue; end
    ok = exist(mfile, 'file') == 2;
    if ok && strcmp(form, '_u')
      ok = ~isempty(regexp(table, ['\{"' base '", f_' base ', \d+, \d+, 1, '], 'once'));
    elseif ok && strcmp(form, '_propagate')
      ok = ~isempty(regexp(table, ['\{"' base '", f_' base ', \d+, \d+, \d, 1\}'], 'once'));
    elseif ok && strcmp(form, '_with')
      ok = ~isempty(strfind(fileread(mfile), '''settings'', true'));
    elseif any(strcmp(form, {'_budget', '_batch'}))
      ok = false;
    end
    if ~ok, missing{end + 1} = n; end %#ok<AGROW>
  end
end
