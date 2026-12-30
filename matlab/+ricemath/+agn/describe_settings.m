function t = describe_settings(s)
% DESCRIBE_SETTINGS  Each setting as a struct array: key, value, std_dev, unit, citation, locator, description,
%   source ('default' or 'changed').
  if nargin < 1 || isempty(s), s = ricemath.agn.settings(); end
  r = ricemath_agn_mex('info');
  if r.status ~= 0, ricemath.agn.raise_(r); end
  info = r.payload;
  base = ricemath.agn.library_defaults_();
  n = size(info, 1);
  t = repmat(struct('key', '', 'value', NaN, 'std_dev', NaN, 'unit', '', 'citation', '', 'locator', '', ...
                    'description', '', 'source', 'default'), n, 1);
  for q = 1:n
    key = info{q, 1};
    t(q).key = key;
    u = info{q, 2}; if strcmp(u, '-'), u = ''; end
    t(q).unit = u; t(q).citation = info{q, 3}; t(q).locator = info{q, 4}; t(q).description = info{q, 5};
    try
      [v, d] = ricemath.agn.settings_get(key, s);
      [v0, d0] = ricemath.agn.settings_get(key, base);
    catch
      continue
    end
    t(q).value = v; t(q).std_dev = d;
    if ~(isequaln(v, v0) && isequaln(d, d0)), t(q).source = 'changed'; end
  end
end
