function t = settings_yaml(s)
% SETTINGS_YAML  The settings as config text (YAML).
  if nargin < 1, s = []; end
  r = ricemath_agn_mex('yaml', ricemath.agn.block_(s), '');
  if r.status ~= 0, ricemath.agn.raise_(r); end
  t = r.payload;
end
