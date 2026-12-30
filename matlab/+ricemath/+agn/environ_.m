function e = environ_()
% ENVIRON_  The variables RICEMATH_AGN_* of the environment as a cell array of {name, value} rows.
  e = cell(0, 2);
  [~, out] = system('env');
  lines = strsplit(out, "\n");
  for q = 1:numel(lines)
    p = strfind(lines{q}, '=');
    if ~isempty(p) && strncmp(lines{q}, 'RICEMATH_AGN_', 13)
      e(end + 1, :) = {lines{q}(1:p(1) - 1), lines{q}(p(1) + 1:end)}; %#ok<AGROW>
    end
  end
end
