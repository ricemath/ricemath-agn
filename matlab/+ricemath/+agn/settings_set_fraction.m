function s = settings_set_fraction(s, key, numerator, denominator)
% SETTINGS_SET_FRACTION  A copy of the settings with a key set to an exact integer ratio.
%   Arguments may be int64; the C core requires magnitudes at most 2^53 and a positive denominator.
  numerator = integer_(numerator, 'numerator');
  denominator = integer_(denominator, 'denominator');
  r = ricemath_agn_mex('set_fraction', ricemath.agn.block_(s), key, numerator, denominator);
  if r.status ~= 0, ricemath.agn.raise_(r); end
  s = ricemath.agn.wrap_(r.payload);
end

function n = integer_(x, name)
  if isa(x, 'int64') && isscalar(x), n = x; return; end
  if ~isnumeric(x) || ~isreal(x) || ~isscalar(x) || ~isfinite(x) || ...
      abs(double(x)) > flintmax || double(x) ~= fix(double(x))
    ricemath.agn.fail_('BadArgument', name, 'use an int64 scalar or an exactly representable integer');
  end
  n = int64(x);
end
