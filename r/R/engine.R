# The call engine of the generated functions. It holds no formula: it checks and recycles the arguments and
# passes them to the registered C routine.

.rmr_enum <- function(x, name, table) {
  if (is.character(x)) {
    hit <- match(tolower(x), names(table))
    if (anyNA(hit)) .rmr_stop("OutOfRange", name, paste("unknown name; use one of", paste(names(table), collapse = ", ")))
    return(unname(table[hit]))
  }
  if (!is.numeric(x) || anyNA(x) || !all(x %in% table)) {
    .rmr_stop("OutOfRange", name, paste("use a name or one of the codes", paste(table, collapse = ", ")))
  }
  as.integer(x)
}

.rmr_std_dev <- function(std_dev, argnames, kinds) {
  pos <- which(kinds == "d")
  if (is.numeric(std_dev) && !is.list(std_dev)) {
    if (length(pos) != 1L) .rmr_stop("BadStdDev", "std_dev", "give a list with one element for each numeric argument")
    std_dev <- list(std_dev)
  }
  if (!is.list(std_dev)) .rmr_stop("BadStdDev", "std_dev", "std_dev is a vector or a list")
  out <- vector("list", length(kinds))
  if (!is.null(names(std_dev)) && all(nzchar(names(std_dev)))) {
    bad <- setdiff(names(std_dev), argnames[pos])
    if (length(bad)) .rmr_stop("BadStdDev", bad[[1]], "no numeric argument of this name")
    for (nm in names(std_dev)) out[[match(nm, argnames)]] <- std_dev[[nm]]
  } else {
    if (length(std_dev) != length(pos)) .rmr_stop("BadStdDev", "std_dev", "one element for each numeric argument")
    for (j in seq_along(pos)) out[[pos[j]]] <- std_dev[[j]]
  }
  out
}

.rmr_run <- function(fun, argnames, kinds, args, std_dev, settings, set_key, has_settings, can_u, out) {
  uncertain <- !is.null(std_dev)
  if (uncertain && !can_u) .rmr_stop("Unavailable", "std_dev", "this function has no uncertain form")
  sds <- if (uncertain) .rmr_std_dev(std_dev, argnames, kinds) else vector("list", length(kinds))
  for (k in seq_along(args)) {
    if (kinds[k] == "d") {
      if (!is.numeric(args[[k]]) && !is.logical(args[[k]])) .rmr_stop("BadArgument", argnames[k], "not a number")
      args[[k]] <- as.double(args[[k]])
      sds[[k]] <- if (is.null(sds[[k]])) rep(0, length(args[[k]])) else as.double(sds[[k]])
    } else {
      args[[k]] <- .rmr_enum(args[[k]], argnames[k], .RMR_ENUMS[[kinds[k]]])
      sds[[k]] <- 0
    }
  }
  lens <- c(vapply(args, length, 1L), vapply(sds[kinds == "d"], length, 1L))
  n <- if (any(lens == 0L)) 0L else max(lens)
  for (k in seq_along(args)) {
    for (what in c("a", "s")) {
      v <- if (what == "a") args[[k]] else sds[[k]]
      if (length(v) != n) {
        if (length(v) != 1L && n > 0L) .rmr_stop("Length", argnames[k], "the arguments have different lengths")
        v <- rep_len(v, n)
        if (what == "a") args[[k]] <- v else sds[[k]] <- v
      }
    }
  }
  blk <- if (has_settings) .rmr_block(settings) else NULL
  if (!is.null(set_key) && !(is.character(set_key) && length(set_key) == 1L)) {
    .rmr_stop("BadArgument", "set_key", "one text value")
  }
  res <- .Call(fun, blk, set_key, args, sds, uncertain)
  if (.rmr_is_error(res)) .rmr_raise(res)
  value <- res[[1]]
  if (out == "int") {
    value <- names(.RMR_ENUMS$Class)[match(value, .RMR_ENUMS$Class)]
  }
  if (!uncertain) return(value)
  data.frame(value = value, std_dev = res[[2]],
             warning = c("none", "near_limit", "outside_calibration")[res[[3]] + 1L],
             warning_input = res[[4]], stringsAsFactors = FALSE)
}
