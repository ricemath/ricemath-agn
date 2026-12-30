function s = library_defaults_()
% LIBRARY_DEFAULTS_  The defaults of the library.
  r = ricemath_agn_mex('default');
  if r.status ~= 0, ricemath.agn.raise_(r); end
  s = ricemath.agn.wrap_(r.payload);
end
