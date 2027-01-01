function fingerprint = settings_fingerprint(s)
% SETTINGS_FINGERPRINT  The C library fingerprint as a uint64, preserving every bit.
  if nargin < 1, s = []; end
  r = ricemath_agn_mex('fingerprint', ricemath.agn.block_(s));
  if r.status ~= 0, ricemath.agn.raise_(r); end
  fingerprint = r.payload;
end
