% Runs all the tests of the package. The folder of the built gateway is RMX_DIR. A failure ends with status 1.
here = fileparts(mfilename('fullpath'));
addpath(here);
failed = 0;
for t = {'test_replay', 'test_language_gaps', 'test_errors', 'test_settings', 'test_uncertain', 'test_coverage', 'test_readme'}
  try
    feval(t{1});
  catch e
    failed = failed + 1;
    fprintf('FAIL %s: %s\n', t{1}, e.message);
  end
end
if failed > 0, exit(1); end
disp('MATLAB tests pass');
