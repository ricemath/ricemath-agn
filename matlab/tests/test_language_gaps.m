function test_language_gaps()
% Given generated oracle rows, when settings and array aliases run, then they replay
% the reference values. No numerical fixture value is copied into this test.
setup_paths;
s = ricemath.agn.library_defaults_();
check_(ricemath.agn.settings_validate(s), 'default settings validate');
rows = tsv_lines_(fullfile(repo_root, 'tests', 'data', 'plain_api.tsv'));
array_names = {'eddington_ratio', 'single_epoch_log_mass_msun', ...
  'bolometric_luminosity_continuum_erg_s', 'nii_class', 'sii_class', 'oi_class', ...
  'double_power_law_per_dex', 'double_power_law_per_mag', 'bolometric_lf_per_dex_mpc3'};
seen = {};
fingerprint_seen = false; fraction_seen = false; validation_seen = false;
for row = rows
  f = row{1}; expr = f{1};
  if strcmp(expr, 'Settings::DEFAULT.fingerprint()')
    % Build uint64 from decimal characters: str2double would lose low bits.
    want = uint64(0);
    for digit = f{2}, want = want * uint64(10) + uint64(double(digit) - double('0')); end
    got = ricemath.agn.settings_fingerprint(s);
    check_(isa(got, 'uint64') && got == want, 'fingerprint bits replay');
    fingerprint_seen = true;
  elseif strcmp(expr, 'Settings::DEFAULT.validate()')
    check_(strcmp(f{2}, 'Ok(())') && ricemath.agn.settings_validate(s), 'validate replay');
    validation_seen = true;
  elseif ~isempty(strfind(expr, 's.set_fraction('))
    args = regexp(expr, 'set_fraction\("([^"]+)",(-?\d+),(-?\d+)\)', 'tokens', 'once');
    value = regexp(f{2}, 'value: ([^,]+), std_dev: ([^ }]+)', 'tokens', 'once');
    check_(~isempty(args) && ~isempty(value), 'fraction fixture shape');
    changed = ricemath.agn.settings_set_fraction(s, args{1}, int64(str2double(args{2})), int64(str2double(args{3})));
    [got, sd] = ricemath.agn.settings_get(args{1}, changed);
    check_(got == str2double(value{1}) && sd == str2double(value{2}), 'fraction replay');
    check_(ricemath.agn.settings_validate(changed), 'changed settings validate');
    check_(ricemath.agn.settings_fingerprint(changed) ~= ricemath.agn.settings_fingerprint(s), 'changed fingerprint');
    check_(isequal(s, ricemath.agn.library_defaults_()), 'fraction leaves original unchanged');
    % Exercise the core's exact-integer bound without rounding at the MEX boundary.
    large = int64(flintmax);
    exact = ricemath.agn.settings_set_fraction(s, 'density_condensation_factor', large, large);
    check_(ricemath.agn.settings_get('density_condensation_factor', exact) == double(large / large), 'large fraction');
    expect_error_('ricemath:agn:BadNumber', @() ricemath.agn.settings_set_fraction(s, args{1}, large + int64(1), large));
    expect_error_('ricemath:agn:BadNumber', @() ricemath.agn.settings_set_fraction(s, args{1}, intmin('int64'), int64(1)));
    expect_error_('ricemath:agn:BadNumber', @() ricemath.agn.settings_set_fraction(s, args{1}, int64(1), int64(0)));
    expect_error_('ricemath:agn:BadArgument', @() ricemath.agn.settings_set_fraction(s, args{1}, pi, int64(1)));
    expect_error_('ricemath:agn:BadArgument', @() ricemath.agn.settings_set_fraction(s, args{1}, [1 2], int64(1)));
    expect_error_('ricemath:agn:BadArgument', @() ricemath.agn.settings_set_fraction(s, args{1}, uint64(intmax('uint64')), int64(1)));
    expect_error_('ricemath:agn:UnknownKey', @() ricemath.agn.settings_set_fraction(s, 'unknown_key', int64(1), int64(1)));
    fraction_seen = true;
  end
  call = regexp(expr, '^(\w+)\(([^()]*)\)$', 'tokens', 'once');
  if isempty(call) || ~any(strcmp(call{1}, array_names)), continue; end
  raw = strsplit(call{2}, ','); args = cell(size(raw));
  for j = 1:numel(raw)
    a = strtrim(raw{j});
    if ~isempty(strfind(a, '::'))
      parts = strsplit(a, '::'); args{j} = strrep(lower(parts{end}), 'angstrom', '');
    else
      args{j} = str2double(a);
    end
  end
  result = regexp(f{2}, '^Ok\(([^()]*)\)$', 'tokens', 'once');
  check_(~isempty(result), 'plain fixture result');
  if any(strcmp(call{1}, {'nii_class', 'sii_class', 'oi_class'}))
    want = lower(result{1});
  else
    want = str2double(result{1});
  end
  replay_array_(call{1}, args, want);
  seen{end + 1} = call{1}; %#ok<AGROW>
end
% Named-set virial rows exercise the tenth array alias with independent oracle values.
for row = tsv_lines_(fullfile(repo_root, 'tests', 'data', 'virial.tsv'))
  f = row{1};
  if ~strcmp(f{1}, 'virial_log_mass_msun'), continue; end
  args = [{f{2}}, num2cell(str2double(strsplit(f{3}, ';')))];
  replay_array_(f{1}, args, str2double(f{4}));
  seen{end + 1} = f{1}; %#ok<AGROW>
  break; % The first oracle set is shipped; other rows also describe unshipped calibrations.
end
check_(numel(unique(seen)) == numel(array_names) + 1, 'all ten array aliases replayed');
check_(fingerprint_seen && fraction_seen && validation_seen, 'all three settings operations replayed');
expect_error_('ricemath:agn:BadArgument', @() ricemath.agn.settings_validate(struct()));
expect_error_('ricemath:agn:BadArgument', @() ricemath.agn.settings_fingerprint(struct()));
check_(ricemath.agn.settings_validate(), 'implicit settings validate');
check_(isa(ricemath.agn.settings_fingerprint(), 'uint64'), 'implicit settings fingerprint');
printf('ok test_language_gaps (ten array aliases, three settings operations)\n');

end

function replay_array_(name, args, want)
  j = find(cellfun(@isnumeric, args), 1);
  check_(~isempty(j), 'numeric array argument');
  args{j} = repmat(args{j}, 1, 2);
  got = ricemath.agn.(name)(args{:});
  check_(isequal(size(got), [1 2]), [name ' row shape']);
  if ischar(want)
    check_(all(strcmp(got, want)), [name ' classes replay']);
  else
    check_(all(abs(got - want) <= 1e-12 * max(1, abs(want))), [name ' values replay']);
  end
  args{j} = args{j}';
  got = ricemath.agn.(name)(args{:});
  check_(isequal(size(got), [2 1]), [name ' column shape']);
  args{j} = [];
  got = ricemath.agn.(name)(args{:});
  check_(isempty(got), [name ' empty arrays']);
  other = find(cellfun(@isnumeric, args) & (1:numel(args) ~= j), 1);
  if ~isempty(other)
    args{j} = [1 2]; args{other} = [1 2 3];
    expect_error_('ricemath:agn:Length', @() ricemath.agn.(name)(args{:}));
  end
end

function expect_error_(identifier, call)
  caught = false;
  try, call(); catch e
    caught = true;
    check_(strcmp(e.identifier, identifier), ['expected ' identifier ', got ' e.identifier]);
  end
  check_(caught, ['expected error ' identifier]);
end
