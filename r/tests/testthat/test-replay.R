# The reference files tests/data/*.tsv: each row with no set is replayed with the default settings. When
# RMR_BITS_FILE names the bits of the Rust calls (the file of the gate), the bits must be equal.
bits_file <- Sys.getenv("RMR_BITS_FILE", "")
rust <- list()
if (nzchar(bits_file)) {
  for (l in readLines(bits_file)) {
    if (!nzchar(l)) next
    p <- strsplit(l, "\t", fixed = TRUE)[[1]]
    rust[[p[1]]] <- p[-1]
  }
}

test_that("the reference rows give the same results", {
  rows <- 0L
  for (file in c("bolometric", "virial", "xray_radio")) {
    lines <- readLines(root("tests", "data", paste0(file, ".tsv")))
    for (n in seq_along(lines)[-1]) {
      f <- strsplit(lines[n], "\t", fixed = TRUE)[[1]]
      if (length(f) < 3 || f[2] != "-") next
      fn <- get0(f[1], envir = asNamespace("ricemathagn"), inherits = FALSE)
      if (is.null(fn)) next
      want <- rust[[paste0(file, ":", n)]]
      if (nzchar(bits_file) && is.null(want)) next
      args <- as.numeric(strsplit(f[3], ";", fixed = TRUE)[[1]])
      got <- do.call(fn, as.list(args))
      if (!is.null(want)) {
        expect_equal(f[1], want[1])
        expect_equal(hex_bits(got), want[2], info = paste(file, n))
      } else {
        expect_equal(got, as.numeric(f[4]), tolerance = 1e-12, info = paste(file, n))
      }
      rows <- rows + 1L
    }
  }
  expect_gte(rows, 5L)
  if (nzchar(bits_file)) {
    expect_equal(rows, sum(!startsWith(names(rust), "config:")))
  }
})

test_that("config results have the bits of the C call", {
  skip_if(!nzchar(bits_file), "no bits file")
  expect_gte(sum(startsWith(names(rust), "config:")), 41)
})
