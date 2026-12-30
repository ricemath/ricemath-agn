function s = state_(new)
% STATE_  The default settings of the process. At the first use: the file of RICEMATH_CONFIG (section agn), then
%   the variables RICEMATH_AGN_*. With an argument it replaces the default and gives the old one.
  persistent current
  if isempty(current)
    current = ricemath.agn.settings_from_env_(ricemath.agn.settings_from_config_());
  end
  s = current;
  if nargin > 0, current = new; end
end
