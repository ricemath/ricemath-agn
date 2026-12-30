function b = block_(s)
% BLOCK_  The bytes of a settings object; the default settings when s is empty.
  if nargin < 1 || isempty(s), s = ricemath.agn.settings(); end
  if ~(isstruct(s) && isfield(s, 'ricemath_agn_settings'))
    ricemath.agn.fail_('BadArgument', 'settings', 'not a settings object; use settings(), settings_from_file() or settings_from_env()');
  end
  b = s.block;
end
