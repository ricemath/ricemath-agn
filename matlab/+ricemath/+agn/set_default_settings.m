function old = set_default_settings(s)
% SET_DEFAULT_SETTINGS  Replaces the default settings of the process; gives the old settings.
  ricemath.agn.block_(s);
  old = ricemath.agn.state_(s);
end
