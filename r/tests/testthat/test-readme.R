test_that("the user page has the mark and its examples give the output under them", {
  text <- paste(readLines(root("r", "README.md"), encoding = "UTF-8"), collapse = "\n")
  expect_true(startsWith(text, "<!-- user-page -->"))
  m <- gregexpr("(?s)```r\n(.*?)```\n\n```output\n(.*?)```", text, perl = TRUE)
  blocks <- regmatches(text, m)[[1]]
  expect_gte(length(blocks), 4)
  env <- new.env()
  for (b in blocks) {
    code <- sub("(?s)^```r\n(.*?)```\n\n```output\n.*$", "\\1", b, perl = TRUE)
    want <- sub("(?s)^.*```output\n(.*?)```$", "\\1", b, perl = TRUE)
    got <- capture.output(for (e in parse(text = code)) {
      v <- withVisible(eval(e, env))
      if (v$visible) print(v$value)
    })
    expect_equal(paste0(paste(got, collapse = "\n"), "\n"), want)
  }
})
