function m = measured(value, std_dev)
% MEASURED  A number with a standard deviation, to give as an argument of a function.
  if nargin < 2, std_dev = 0; end
  m = struct('value', value, 'std_dev', std_dev, 'ricemath_agn_measured', true);
end
