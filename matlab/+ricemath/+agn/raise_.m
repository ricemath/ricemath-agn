function raise_(r)
% RAISE_  Turns the error struct of the gateway into an error with the id ricemath:agn:<kind>.
  codes = [1 2 3 4 5 6 10 11 20 21 22 30 31 32 33 34 35 36 37 38 39 1000];
  kinds = {'NullPointer', 'Internal', 'BadUtf8', 'Misaligned', 'BufferTooSmall', 'Length', 'OutOfRange', 'NotFinite', ...
           'BadStdDev', 'BadCorrelation', 'Unavailable', 'UnknownKey', 'UnknownSet', 'BadNumber', 'OutOfRange', ...
           'NegativeStdDev', 'BadSyntax', 'TooDeep', 'DuplicateKey', 'DuplicateSection', 'NotSupported', 'Internal'};
  hit = find(codes == r.status, 1);
  if isempty(hit), kind = sprintf('Status%d', r.status); else, kind = kinds{hit}; end
  ricemath.agn.fail_(kind, r.argument, r.reason, r.line, r.index);
end
