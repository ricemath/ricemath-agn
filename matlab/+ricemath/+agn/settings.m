function s = settings()
% SETTINGS  The default settings of the process: the library defaults, then the file of RICEMATH_CONFIG
%   (section agn), then the variables RICEMATH_AGN_*. No other file is read.
  s = ricemath.agn.state_();
end
