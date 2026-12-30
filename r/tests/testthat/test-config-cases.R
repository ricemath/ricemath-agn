# Each case of spec/config_cases.tsv, through the C library parser.
lines <- readLines(root("spec", "config_cases.tsv"), encoding = "UTF-8")
lines <- lines[nzchar(lines) & !startsWith(lines, "#")]

test_that("all the cases are there", expect_gte(length(lines), 41))

for (line in lines) {
  f <- strsplit(line, "\t", fixed = TRUE)[[1]]
  local({
    id <- f[1]; form <- f[2]; text <- unescape(f[3]); expect <- f[4]
    checks <- if (length(f) >= 5) strsplit(f[5], ";", fixed = TRUE)[[1]] else character()
    test_that(paste("config case", id), {
      defaults <- ricemathagn:::.rmr_library_defaults()
      mode <- if (form == "yaml") 0L else 1L
      want <- strsplit(expect, " ", fixed = TRUE)[[1]]
      if (want[1] == "ok") {
        s <- ricemathagn:::.rmr_apply_text(defaults, text, mode)
        res <- ricemathagn:::.rmr_call(.Call(ricemathagn:::rmr_settings_apply, defaults$block, mode, text, NULL))
        expect_equal(res[[2]], as.integer(want[2]))
        base <- s
      } else {
        err <- tryCatch(ricemathagn:::.rmr_apply_text(defaults, text, mode), ricemath_agn_error = function(e) e)
        expect_s3_class(err, "ricemath_agn_error")
        expect_equal(err$kind, want[2])
        expect_equal(err$line, as.integer(want[3]))
        base <- defaults
      }
      for (check in checks) {
        kv <- strsplit(check, "=", fixed = TRUE)[[1]]
        vs <- as.numeric(strsplit(kv[2], " ", fixed = TRUE)[[1]])
        got <- settings_get(kv[1], base)
        expect_equal(unname(got), vs, tolerance = 1e-14)
      }
    })
  })
}

test_that("a yaml case also passes through a file", {
  path <- tempfile(fileext = ".yml")
  writeLines("agn:\n  constants.speed_of_light: 3e8", path)
  expect_equal(unname(settings_get("constants.speed_of_light", settings_from_file(path)))[1], 3e8)
  expect_error(settings_from_file(tempfile()), class = "ricemath_agn_error")
})
