function fail_(kind, argument, reason, line, index)
% FAIL_  Raises ricemath:agn:<kind>; the message names the argument.
  msg = kind;
  if nargin > 1 && ~isempty(argument), msg = [msg ' (' argument ')']; end
  if nargin > 2 && ~isempty(reason), msg = [msg ': ' reason]; end
  if nargin > 3 && line > 0, msg = sprintf('%s [line %d]', msg, line); end
  if nargin > 4 && index > 0, msg = sprintf('%s [element %d]', msg, index); end
  error(['ricemath:agn:' kind], '%s', msg);
end
