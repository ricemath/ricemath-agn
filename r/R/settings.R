# Settings. R reads the files and the environment; the C library parses the text.

.rmr_state <- new.env(parent = emptyenv())

.rmr_wrap <- function(block) structure(list(block = block), class = "ricemath_agn_settings")

.rmr_call <- function(res, file = NULL) {
  if (.rmr_is_error(res)) .rmr_raise(res, file)
  res
}

.rmr_block <- function(settings) {
  if (is.null(settings)) settings <- settings()
  if (!inherits(settings, "ricemath_agn_settings")) {
    .rmr_stop("BadArgument", "settings", "not a settings object; use settings(), settings_from_file() or settings_from_env()")
  }
  settings$block
}

.rmr_read_text <- function(path) {
  if (!is.character(path) || length(path) != 1L || !file.exists(path)) {
    .rmr_stop("BadArgument", "path", "the file does not exist", file = as.character(path)[1])
  }
  paste0(paste(readLines(path, warn = FALSE, encoding = "UTF-8"), collapse = "\n"), "\n")
}

.rmr_apply_text <- function(s, text, mode, file = NULL) {
  res <- .rmr_call(.Call(rmr_settings_apply, s$block, mode, text, NULL), file)
  .rmr_wrap(res[[1]])
}

.rmr_apply_env <- function(s, environ) {
  for (name in sort(names(environ)[startsWith(names(environ), "RICEMATH_AGN_")])) {
    res <- .rmr_call(.Call(rmr_settings_apply, s$block, 2L, name, as.character(environ[[name]])))
    s <- .rmr_wrap(res[[1]])
  }
  s
}

.rmr_library_defaults <- function() .rmr_wrap(.rmr_call(.Call(rmr_settings_default)))

#' The default settings of the process
#'
#' At load the package reads the file that `RICEMATH_CONFIG` names (section `agn`) and then the variables
#' `RICEMATH_AGN_*`. It reads no other file. With neither, the settings are the defaults of the library.
#' @return A settings object.
settings <- function() {
  .rmr_state$default
}

#' Settings from a `.yml` file (section `agn`), on top of the defaults of the library.
#' @param path The file.
settings_from_file <- function(path) {
  .rmr_apply_text(.rmr_library_defaults(), .rmr_read_text(path), 0L, file = path)
}

#' Settings from the variables `RICEMATH_AGN_*`, on top of the defaults of the library.
#' @param environ A named character vector; default `Sys.getenv()`.
settings_from_env <- function(environ = NULL) {
  if (is.null(environ)) environ <- Sys.getenv()
  .rmr_apply_env(.rmr_library_defaults(), environ)
}

#' Replace the default settings of the process.
#' @param s A settings object.
#' @return The old default settings, invisibly.
set_default_settings <- function(s) {
  .rmr_block(s)
  old <- .rmr_state$default
  .rmr_state$default <- s
  invisible(old)
}

#' The settings as config text.
#' @param s A settings object; default `settings()`.
settings_yaml <- function(s = NULL) {
  .rmr_call(.Call(rmr_settings_yaml, .rmr_block(s)))[[1]]
}

#' The value and the standard deviation of one key.
#' @param key For example "constants.speed_of_light".
#' @param s A settings object; default `settings()`.
settings_get <- function(key, s = NULL) {
  v <- .rmr_call(.Call(rmr_settings_get, .rmr_block(s), key))
  c(value = v[[1]], std_dev = v[[2]])
}

#' A copy of the settings with one key changed (a number, or a set name as text).
#' @param s A settings object.
#' @param key The key.
#' @param value A number or the name of a set.
#' @param std_dev The standard deviation of a number.
settings_set <- function(s, key, value, std_dev = 0) {
  .rmr_wrap(.rmr_call(.Call(rmr_settings_set, .rmr_block(s), key, value, std_dev)))
}

#' Each setting with value, standard deviation, unit, citation and whether it differs from the library default.
#' @param s A settings object; default `settings()`.
#' @return A data frame.
describe_settings <- function(s = NULL) {
  s <- if (is.null(s)) settings() else s
  info <- .rmr_call(.Call(rmr_settings_info_all))
  base <- .rmr_library_defaults()
  get <- function(key, obj) tryCatch(settings_get(key, obj), ricemath_agn_error = function(e) c(value = NA_real_, std_dev = NA_real_))
  keys <- info[[1]]
  now <- t(vapply(keys, get, c(value = 0, std_dev = 0), obj = s))
  was <- t(vapply(keys, get, c(value = 0, std_dev = 0), obj = base))
  changed <- !mapply(identical, as.numeric(now[, 1]), as.numeric(was[, 1])) | !mapply(identical, as.numeric(now[, 2]), as.numeric(was[, 2]))
  data.frame(key = keys, value = unname(now[, 1]), std_dev = unname(now[, 2]),
             unit = ifelse(info[[2]] == "-", "", info[[2]]), citation = info[[3]], locator = info[[4]],
             description = info[[5]], source = ifelse(changed, "changed", "default"), stringsAsFactors = FALSE)
}

#' Copy settings with an exact fraction. Signed 64-bit integers may be text.
settings_set_fraction <- function(s, key, num, den) {
  integer_text <- function(x) {
    if (is.numeric(x)) {
      if (length(x) != 1L || !is.finite(x) || abs(x) > 2^53 - 1 || x != floor(x)) {
        .rmr_stop("BadArgument", "fraction", "use exact integers or signed 64-bit integer text")
      }
      x <- sprintf("%.0f", x)
    }
    if (!is.character(x) || length(x) != 1L || is.na(x) || !grepl("^-?[0-9]+$", x)) {
      .rmr_stop("BadArgument", "fraction", "use one integer or integer text")
    }
    x
  }
  if (!is.character(key) || length(key) != 1L || is.na(key)) {
    .rmr_stop("BadArgument", "key", "use one text value")
  }
  .rmr_wrap(.rmr_call(.Call(rmr_settings_set_fraction, .rmr_block(s), key,
                           integer_text(num), integer_text(den))))
}

#' Validate all settings. Return TRUE or raise ricemath_agn_error.
settings_validate <- function(s = NULL) {
  .rmr_call(.Call(rmr_settings_validate, .rmr_block(s)))
}
