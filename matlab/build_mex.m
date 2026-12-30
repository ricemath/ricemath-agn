function build_mex(capi_dir, out_dir)
% BUILD_MEX  Builds the MEX gateway. capi_dir has libricemath_agn_capi.a; out_dir gets ricemath_agn_mex.
  here = fileparts(mfilename('fullpath'));
  inc = fullfile(here, '..', 'capi', 'include');
  gen = fullfile(here, 'generated');
  lib = fullfile(capi_dir, 'libricemath_agn_capi.a');
  if exist(lib, 'file') ~= 2, error('build_mex:nolib', 'the file %s does not exist', lib); end
  mex(['-I' inc], ['-I' gen], '-output', fullfile(out_dir, 'ricemath_agn_mex'), ...
      fullfile(here, 'src', 'ricemath_agn_mex.c'), lib, '-lm', '-ldl', '-lpthread');
end
