# At load the package reads the file of RICEMATH_CONFIG and the variables RICEMATH_AGN_*, and no other file.
# A wrong file or variable stops the load with the error, as an import does in the other languages.
.onLoad <- function(libname, pkgname) {
  s <- .rmr_library_defaults()
  cfg <- Sys.getenv("RICEMATH_CONFIG", "")
  if (nzchar(cfg)) s <- .rmr_apply_text(s, .rmr_read_text(cfg), 0L, file = cfg)
  .rmr_state$default <- .rmr_apply_env(s, Sys.getenv())
}
