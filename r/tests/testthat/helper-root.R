# The root of the repository: the tests run in r/tests/testthat.
root <- function(...) {
  base <- Sys.getenv("RMR_ROOT", "")
  if (!nzchar(base)) base <- normalizePath(file.path(testthat::test_path(), "..", "..", ".."))
  file.path(base, ...)
}
hex_bits <- function(x) paste(as.character(writeBin(x, raw(), endian = "big")), collapse = "")
unescape <- function(t) {
  t <- gsub("\\n", "\n", t, fixed = TRUE)
  t <- gsub("\\r", "\r", t, fixed = TRUE)
  gsub("\\t", "\t", t, fixed = TRUE)
}
