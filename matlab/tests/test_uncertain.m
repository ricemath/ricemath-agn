% The uncertain forms: standard deviations, correlation (propagate) and the note (warning).
setup_paths;
[v, s, w, wi] = ricemath.agn.eddington_luminosity_erg_s(ricemath.agn.measured(1e8, 1e7));
check_(abs(s / v - 0.1) < 1e-12, 'the relative standard deviation of a linear function');
check_(strcmp(w, 'none') && isempty(wi), 'no note');
[v2, s2] = ricemath.agn.eddington_luminosity_erg_s([1e7 1e8]);
check_(all(s2 >= 0 & s2 < 1e-6 * v2) && isequal(size(v2), [1 2]), 'only the standard deviation of the settings with two outputs');
[~, s3, ~, ~, g] = ricemath.agn.eddington_luminosity_erg_s(ricemath.agn.measured(1e8, 1e7), 'correlation', 1);
check_(abs(s3 - s) <= 1e-12 * s && g > 0, 'propagate agrees with the uncertain form');
try, ricemath.agn.eddington_luminosity_erg_s(ricemath.agn.measured(1e8, -1)); catch e
  check_(strcmp(e.identifier, 'ricemath:agn:BadStdDev'), 'a negative standard deviation');
end
try, ricemath.agn.eddington_luminosity_erg_s(ricemath.agn.measured(1e8, 1), 'correlation', [1 2; 3 4]); catch e
  check_(strncmp(e.identifier, 'ricemath:agn:BadCorrelation', 27), 'a wrong correlation matrix');
end
printf('ok test_uncertain\n');
