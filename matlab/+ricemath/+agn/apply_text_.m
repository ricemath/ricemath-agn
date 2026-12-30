function s = apply_text_(s, text, mode, file)
% APPLY_TEXT_  Applies config text (mode 0: yaml, 1: env text) on top of s.
  r = ricemath_agn_mex('apply', s.block, mode, text, '');
  if r.status ~= 0, ricemath.agn.raise_(r); end
  s = ricemath.agn.wrap_(r.payload);
end
