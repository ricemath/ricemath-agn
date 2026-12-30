function [value, std_dev] = settings_get(key, s)
% SETTINGS_GET  The value and the standard deviation of one key, for example 'constants.speed_of_light'.
  if nargin < 2, s = []; end
  r = ricemath_agn_mex('get', ricemath.agn.block_(s), key);
  if r.status ~= 0, ricemath.agn.raise_(r); end
  value = r.payload(1); std_dev = r.payload(2);
end
