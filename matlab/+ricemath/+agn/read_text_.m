function t = read_text_(path)
% READ_TEXT_  The text of a file; the C library parses it.
  if ~ischar(path) || isempty(path) || exist(path, 'file') ~= 2
    ricemath.agn.fail_('BadArgument', 'path', ['the file does not exist: ' path]);
  end
  fid = fopen(path, 'r');
  t = fread(fid, Inf, 'char=>char')';
  fclose(fid);
  t = [regexprep(t, '\n$', '') sprintf('\n')];
end
