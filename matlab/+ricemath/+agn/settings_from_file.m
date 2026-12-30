function s = settings_from_file(path)
% SETTINGS_FROM_FILE  Settings from a .yml file (section agn), on top of the defaults of the library.
  s = ricemath.agn.apply_text_(ricemath.agn.library_defaults_(), ricemath.agn.read_text_(path), 0, path);
end
