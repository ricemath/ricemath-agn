# Errors: a condition of class `ricemath_agn_error` with the fields kind, argument and reason.

.RMR_KINDS <- c(
  "1" = "NullPointer", "2" = "Internal", "3" = "BadUtf8", "4" = "Misaligned", "5" = "BufferTooSmall",
  "6" = "Length", "10" = "OutOfRange", "11" = "NotFinite", "20" = "BadStdDev", "21" = "BadCorrelation",
  "22" = "Unavailable", "30" = "UnknownKey", "31" = "UnknownSet", "32" = "BadNumber", "33" = "OutOfRange",
  "34" = "NegativeStdDev", "35" = "BadSyntax", "36" = "TooDeep", "37" = "DuplicateKey",
  "38" = "DuplicateSection", "39" = "NotSupported"
)

#' The condition of an error of the package
#'
#' @param kind The kind, for example "OutOfRange" or "UnknownKey".
#' @param argument The name of the argument or input, or "".
#' @param reason The reason.
#' @param ... More fields: status, line, index, file.
#' @return A condition of class `ricemath_agn_error`.
ricemath_agn_error <- function(kind, argument = "", reason = "", ...) {
  argument <- if (is.na(argument)) "" else argument
  reason <- if (is.na(reason)) "" else reason
  msg <- paste0(kind, if (nzchar(argument)) paste0(" (", argument, ")") else "",
                if (nzchar(reason)) paste0(": ", reason) else "")
  structure(class = c("ricemath_agn_error", "error", "condition"),
            list(message = msg, call = NULL, kind = kind, argument = argument, reason = reason, ...))
}

.rmr_stop <- function(kind, argument = "", reason = "", ...) {
  stop(ricemath_agn_error(kind, argument, reason, ...))
}

.rmr_is_error <- function(x) inherits(x, "rmr_c_error")

.rmr_raise <- function(x, file = NULL) {
  kind <- unname(.RMR_KINDS[as.character(x$status)])
  if (is.na(kind)) kind <- paste0("Status", x$status)
  stop(ricemath_agn_error(kind, x$argument, x$reason, status = x$status, line = x$line,
                          index = if (x$index > 0) x$index else NA_integer_, file = file))
}
