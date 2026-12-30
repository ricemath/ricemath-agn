function s = settings_from_env(names, values)
% SETTINGS_FROM_ENV  Settings from the variables RICEMATH_AGN_*, on top of the defaults of the library.
%   settings_from_env() reads the environment; settings_from_env(names, values) takes two cell arrays.
  s = ricemath.agn.library_defaults_();
  if nargin == 0
    s = ricemath.agn.settings_from_env_(s);
  else
    s = ricemath.agn.settings_from_env_(s, names(:), values(:));
  end
end
