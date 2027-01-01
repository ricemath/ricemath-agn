% The coverage test: each function of the C header (plain form and each uncertain form) is in matlab/ or is named
% in matlab/README.md with a reason. A copy of matlab/ without one function must fail and name it.
setup_paths;
header = fullfile(repo_root, 'capi', 'include', 'ricemath_agn.h');
m = coverage_missing(matlab_dir, header);
check_(isempty(m), ['not covered: ' strjoin(m, ', ')]);
tmp = tempname();
copyfile(matlab_dir, tmp);
delete(fullfile(tmp, '+ricemath', '+agn', 'eddington_luminosity_erg_s.m'));
m2 = coverage_missing(tmp, header);
check_(any(strcmp(m2, 'eddington_luminosity_erg_s')), 'the copy without one function must fail and name it');
check_(any(strcmp(m2, 'eddington_luminosity_erg_s_u')), 'its uncertain form is named too');
rmdir(tmp, 's');
% "not written yet" is not a reason
tmp = tempname();
copyfile(matlab_dir, tmp);
t = fileread(fullfile(tmp, 'README.md'));
t = strrep(t, 'The result is a record with three parts', 'not written yet');
fid = fopen(fullfile(tmp, 'README.md'), 'w'); fputs(fid, t); fclose(fid);
m3 = coverage_missing(tmp, header);
check_(any(~cellfun(@isempty, regexp(m3, '_budget$'))), '"not written yet" must fail the test');
rmdir(tmp, 's');
printf('ok test_coverage\n');
