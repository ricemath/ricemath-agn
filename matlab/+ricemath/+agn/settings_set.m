function s = settings_set(s, key, value, std_dev)
% SETTINGS_SET  A copy of the settings with one key changed (a number, or a set name as text).
  if nargin < 4, std_dev = 0; end
  r = ricemath_agn_mex('set', ricemath.agn.block_(s), key, value, std_dev);
  if r.status ~= 0, ricemath.agn.raise_(r); end
  s = ricemath.agn.wrap_(r.payload);
end
