% The settings: defaults, files, variables, default of the process, YAML, describe, and the cases of
% spec/config_cases.tsv through the parser of the C library.
setup_paths;
s0 = ricemath.agn.settings();
[v, sd] = ricemath.agn.settings_get('constants.speed_of_light', s0);
check_(v == 299792458 && sd == 0, 'default speed of light');
s1 = ricemath.agn.settings_set(s0, 'constants.speed_of_light', 3e8);
check_(ricemath.agn.settings_get('constants.speed_of_light', s1) == 3e8, 'settings_set');
check_(ricemath.agn.settings_get('constants.speed_of_light', s0) == 299792458, 'the old settings do not change');
a = ricemath.agn.eddington_luminosity_erg_s(1e8);
b = ricemath.agn.eddington_luminosity_erg_s(1e8, 'settings', s1);
check_(a ~= b, 'the settings change the result');
check_(b == ricemath.agn.eddington_luminosity_erg_s(1e8, s1), 'a bare settings argument');
try, ricemath.agn.eddington_luminosity_erg_s(1e8, 'settings', 5); catch e, check_(strcmp(e.identifier, 'ricemath:agn:BadArgument'), 'bad settings'); end
% file
tmp = [tempname() '.yml'];
fid = fopen(tmp, 'w'); fprintf(fid, 'agn:\n  constants.speed_of_light: 3e8\n'); fclose(fid);
sf = ricemath.agn.settings_from_file(tmp);
check_(ricemath.agn.settings_get('constants.speed_of_light', sf) == 3e8, 'settings_from_file');
delete(tmp);
try, ricemath.agn.settings_from_file([tmp '.none']); catch e, check_(strcmp(e.identifier, 'ricemath:agn:BadArgument'), 'missing file'); end
% variables
se = ricemath.agn.settings_from_env({'RICEMATH_AGN_CONSTANTS__SPEED_OF_LIGHT', 'PATH'}, {'3e8', '/x'});
check_(ricemath.agn.settings_get('constants.speed_of_light', se) == 3e8, 'settings_from_env');
setenv('RICEMATH_AGN_CONSTANTS__SPEED_OF_LIGHT', '2e8');
se2 = ricemath.agn.settings_from_env();
check_(ricemath.agn.settings_get('constants.speed_of_light', se2) == 2e8, 'the environment is read');
setenv('RICEMATH_AGN_CONSTANTS__SPEED_OF_LIGHT');
% default of the process
old = ricemath.agn.set_default_settings(s1);
check_(ricemath.agn.eddington_luminosity_erg_s(1e8) == b, 'the new default is used');
ricemath.agn.set_default_settings(old);
check_(ricemath.agn.eddington_luminosity_erg_s(1e8) == a, 'the old default is back');
% yaml and describe
y = ricemath.agn.settings_yaml(s1);
check_(~isempty(strfind(y, 'speed_of_light')), 'yaml names the key');
sy = ricemath.agn.apply_text_(ricemath.agn.library_defaults_(), y, 0);
check_(ricemath.agn.settings_get('constants.speed_of_light', sy) == 3e8, 'yaml round trip');
d = ricemath.agn.describe_settings(ricemath.agn.settings_set(s0, 'radiative_efficiency', 0.2));
check_(numel(d) > 10, 'describe_settings lists the settings');
src = {d.source}; key = {d.key};
check_(strcmp(src{strcmp(key, 'radiative_efficiency')}, 'changed'), 'changed is marked');
check_(sum(strcmp(src, 'changed')) == 1, 'only one setting changed');
% the cases
rows = tsv_lines_(fullfile(repo_root, 'spec', 'config_cases.tsv'));
check_(numel(rows) >= 41, 'fewer than 41 cases');
for q = 1:numel(rows)
  f = rows{q};
  text = strrep(strrep(strrep(f{3}, '\n', "\n"), '\r', "\r"), '\t', "\t");
  want = strsplit(f{4}, ' ');
  mode = double(strcmp(f{2}, 'env'));
  base = ricemath.agn.library_defaults_();
  r = ricemath_agn_mex('apply', base.block, mode, text, '');
  if strcmp(want{1}, 'ok')
    check_(r.status == 0, ['case ' f{1} ' failed: status ' num2str(r.status)]);
    check_(r.extra == str2double(want{2}), ['case ' f{1} ' applied count']);
    cur = ricemath.agn.wrap_(r.payload);
  else
    check_(r.status ~= 0, ['case ' f{1} ' must fail']);
    try, ricemath.agn.raise_(r); catch e, id = e.identifier; end
    check_(strcmp(id, ['ricemath:agn:' want{2}]), ['case ' f{1} ' kind ' id]);
    check_(r.line == str2double(want{3}), ['case ' f{1} ' line ' num2str(r.line)]);
    cur = base;
  end
  if numel(f) >= 5 && ~isempty(f{5})
    for c = strsplit(f{5}, ';')
      kv = strsplit(c{1}, '=');
      vs = str2double(strsplit(kv{2}, ' '));
      [gv, gs] = ricemath.agn.settings_get(kv{1}, cur);
      check_(abs(gv - vs(1)) <= 1e-14 * abs(vs(1)) && gs == vs(2), ['case ' f{1} ' check ' kv{1}]);
    end
  end
end
printf('ok test_settings (%d cases)\n', numel(rows));
