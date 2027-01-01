ns <- asNamespace("ricemathagn")
fns <- setdiff(getNamespaceExports("ricemathagn"),
               c("settings", "settings_from_file", "settings_from_env", "set_default_settings", "settings_yaml",
                 "describe_settings", "settings_get", "settings_set", "settings_set_fraction",
                 "settings_validate", "ricemath_agn_error"))

test_that("there are functions", expect_gte(length(fns), 50))

test_that("each function gives a ricemath_agn_error for one invalid input", {
  for (name in fns[!grepl("_batch$", fns) & !fns %in% c("profile_velocities",
      "gaussian_sum_velocities", "one_over_va_density", "binned_density")]) {
    fn <- get(name, envir = ns)
    formals_ <- names(formals(fn))
    args <- list()
    for (a in setdiff(formals_, c("std_dev", "settings"))) {
      args[[a]] <- if (a == "set_key") "no_such_set" else if (a %in% c("line", "width_kind", "band", "doublet")) 0L else NaN
    }
    err <- tryCatch(do.call(fn, args), ricemath_agn_error = function(e) e)
    expect_s3_class(err, "ricemath_agn_error")
    expect_true(nzchar(err$kind), info = name)
  }
})

test_that("a vector gives a vector and std_dev gives a data frame", {
  m <- c(1e7, 1e8, 1e9)
  expect_equal(eddington_luminosity_erg_s(m) / m, rep(1.257065e38, 3), tolerance = 1e-6)
  r <- eddington_luminosity_erg_s(m, std_dev = 0.1 * m)
  expect_s3_class(r, "data.frame")
  expect_equal(r$value, eddington_luminosity_erg_s(m))
  expect_true(all(r$std_dev > 0))
  expect_equal(r$warning, rep("none", 3))
})

test_that("the settings argument changes the result and a bad one is an error", {
  s <- settings_set(settings(), "constants.speed_of_light", 3e8)
  expect_false(identical(eddington_luminosity_erg_s(1e8, settings = s), eddington_luminosity_erg_s(1e8)))
  expect_error(eddington_luminosity_erg_s(1e8, settings = 1), class = "ricemath_agn_error")
  expect_error(eddington_luminosity_erg_s(1e8, std_dev = list(1, 2)), class = "ricemath_agn_error")
})

test_that("the error has kind, argument and reason", {
  e <- tryCatch(eddington_luminosity_erg_s(-1), error = function(e) e)
  expect_s3_class(e, "ricemath_agn_error")
  expect_equal(e$kind, "OutOfRange")
  expect_equal(e$argument, "mass_msun")
  expect_type(e$reason, "character")
})
