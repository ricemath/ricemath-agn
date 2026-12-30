function s = settings_from_config_()
% SETTINGS_FROM_CONFIG_  The library defaults, with the file that RICEMATH_CONFIG names when it is set.
  s = ricemath.agn.library_defaults_();
  p = getenv('RICEMATH_CONFIG');
  if ~isempty(p), s = ricemath.agn.apply_text_(s, ricemath.agn.read_text_(p), 0, p); end
end
