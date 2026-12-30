test_that("settings() holds the defaults and describe_settings lists each setting", {
  s <- settings()
  expect_s3_class(s, "ricemath_agn_settings")
  d <- describe_settings(s)
  expect_gt(nrow(d), 10)
  expect_true(all(d$source == "default"))
  expect_match(settings_yaml(s), "^agn:")
})

test_that("settings_set, settings_from_env and set_default_settings work", {
  s <- settings_set(settings(), "constants.speed_of_light", 3e8, 5)
  expect_equal(unname(settings_get("constants.speed_of_light", s)), c(3e8, 5))
  r <- settings_set(settings(), "radiative_efficiency", 0.2)
  dd <- describe_settings(r)
  expect_equal(dd$source[dd$key == "radiative_efficiency"], "changed")
  expect_equal(dd$value[dd$key == "radiative_efficiency"], 0.2)
  e <- settings_from_env(c(RICEMATH_AGN_CONSTANTS__SPEED_OF_LIGHT = "3e8", OTHER = "x"))
  expect_equal(unname(settings_get("constants.speed_of_light", e))[1], 3e8)
  expect_error(settings_from_env(c(RICEMATH_AGN_NOPE = "1")), class = "ricemath_agn_error")
  old <- set_default_settings(e)
  on.exit(set_default_settings(old))
  expect_equal(unname(settings_get("constants.speed_of_light"))[1], 3e8)
  expect_error(set_default_settings(1), class = "ricemath_agn_error")
})

test_that("the package reads RICEMATH_CONFIG and RICEMATH_AGN_* at load, and no other file", {
  cfg <- tempfile(fileext = ".yml")
  writeLines("agn:\n  constants.speed_of_light: 3e8", cfg)
  code <- "cat(ricemathagn::settings_get('constants.speed_of_light')[[1]], ricemathagn::settings_get('constants.planck_constant')[[1]], '\\n')"
  lib <- paste(.libPaths(), collapse = .Platform$path.sep)
  run <- function(env) {
    withr_env <- c(paste0("R_LIBS=", lib), env)
    system2(file.path(R.home("bin"), "Rscript"), c("-e", shQuote(code)), env = withr_env, stdout = TRUE, stderr = TRUE)
  }
  out <- run(paste0("RICEMATH_CONFIG=", cfg))
  expect_match(out[1], "^3e\\+08 ")
  out2 <- run(c(paste0("RICEMATH_CONFIG=", cfg), "RICEMATH_AGN_CONSTANTS__SPEED_OF_LIGHT=2e8"))
  expect_match(out2[1], "^2e\\+08 ")
  writeLines("agn:\n  constants.speed_of_light: 7e8", file.path(tempdir(), "ricemath.yml"))
  out3 <- run(character())
  expect_match(out3[1], "^299792458 ")
})
