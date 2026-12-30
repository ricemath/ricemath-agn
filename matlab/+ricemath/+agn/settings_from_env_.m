function s = settings_from_env_(s, names, values)
% SETTINGS_FROM_ENV_  Applies the variables RICEMATH_AGN_* (sorted by name) on top of s.
  if nargin < 2
    e = ricemath.agn.environ_();
    names = e(:, 1); values = e(:, 2);
  end
  keep = find(strncmp(names, 'RICEMATH_AGN_', 13));
  [~, ord] = sort(names(keep));
  for q = keep(ord)(:)'
    r = ricemath_agn_mex('apply', s.block, 2, names{q}, values{q});
    if r.status ~= 0, ricemath.agn.raise_(r); end
    s = ricemath.agn.wrap_(r.payload);
  end
end
