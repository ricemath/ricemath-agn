function rows = tsv_lines_(path)
% TSV_LINES_  The lines of a file, without comments and empty lines, each split at the tabs.
  txt = fileread(path);
  lines = strsplit(txt, "\n");
  rows = {};
  for q = 1:numel(lines)
    l = regexprep(lines{q}, '\r$', '');
    if isempty(l) || l(1) == '#', continue; end
    rows{end + 1} = strsplit(l, "\t", 'CollapseDelimiters', false); %#ok<AGROW>
  end
end
