function valid = settings_validate(s)
% SETTINGS_VALIDATE  True when all settings are finite and in range; raises on error.
  if nargin < 1, s = []; end
  r = ricemath_agn_mex('validate', ricemath.agn.block_(s));
  if r.status ~= 0, ricemath.agn.raise_(r); end
  valid = r.payload;
end
