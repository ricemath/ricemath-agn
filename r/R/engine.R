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
  if (out == "b" && is.null(std_dev)) std_dev <- rep(list(0), sum(kinds == "d"))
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
  if (out == "b") return(data.frame(value = value, from_inputs = res[[5]][, 1],
      from_settings = res[[5]][, 2], scatter = res[[5]][, 3], total = res[[2]],
      warning = c("none", "near_limit", "outside_calibration")[res[[3]] + 1L],
      warning_input = res[[4]], stringsAsFactors = FALSE))
  data.frame(value = value, std_dev = res[[2]],
             warning = c("none", "near_limit", "outside_calibration")[res[[3]] + 1L],
             warning_input = res[[4]], stringsAsFactors = FALSE)
}

# Array and record calls keep each C array together and require scalar controls.
.rmr_extra <- function(fun, args, kinds, settings, set_key, batch, classes) {
  for (i in seq_along(args)) {
    kind <- kinds[i]
    if (kind %in% names(.RMR_ENUMS)) {
      args[[i]] <- .rmr_enum(args[[i]], "enum", .RMR_ENUMS[[kind]])
    } else {
      if (kind == "components") {
        if (!is.matrix(args[[i]]) || ncol(args[[i]]) != 3L) {
          .rmr_stop("BadArgument", "components", "use a numeric matrix with columns flux, velocity_km_s, sigma_km_s")
        }
        args[[i]] <- as.vector(t(args[[i]]))
      }
      if (!is.numeric(args[[i]])) .rmr_stop("BadArgument", "arguments", "use numeric inputs")
      args[[i]] <- as.double(args[[i]])
    }
    if (!kind %in% c("array", "components") && length(args[[i]]) != 1L) {
      .rmr_stop("Length", "arguments", "controls must have length one")
    }
    if (kind == "count" && (!is.finite(args[[i]]) || args[[i]] < 0 ||
                            args[[i]] > 2^53 - 1 || args[[i]] != floor(args[[i]]))) {
      .rmr_stop("OutOfRange", "count", "use a nonnegative exact R integer up to 2^53 - 1")
    }
  }
  if (batch && length(unique(lengths(args[kinds == "array"]))) != 1L) {
    .rmr_stop("Length", "arguments", "batch arrays must have equal lengths")
  }
  if (!is.null(set_key) && (!is.character(set_key) || length(set_key) != 1L || is.na(set_key))) {
    .rmr_stop("BadArgument", "set_key", "use one text value")
  }
  res <- .rmr_call(.Call(fun, .rmr_block(settings), set_key, args, NULL, FALSE))
  if (classes) return(names(.RMR_ENUMS$Class)[match(res, .RMR_ENUMS$Class)])
  res
}
