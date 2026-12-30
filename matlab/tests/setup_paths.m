% Adds the package folder and the folder of the built gateway (RMX_DIR) to the path; sets the repository root.
here = fileparts(mfilename('fullpath'));
matlab_dir = fileparts(here);
repo_root = fileparts(matlab_dir);
if ~isempty(getenv('RMX_DIR')), addpath(getenv('RMX_DIR')); end
addpath(matlab_dir);
