# Given oracle rows, when new R forms call C, then their results replay those rows.
fixture <- function(file) read.delim(root("tests", "data", paste0(file, ".tsv")),
                                   stringsAsFactors = FALSE, check.names = FALSE)
nums <- function(text) as.numeric(strsplit(text, ";", fixed = TRUE)[[1]])

# Plain API fixtures are generated Rust calls. Decode only numeric and enum inputs.
plain_rows <- function() {
  lines <- readLines(root("tests", "data", "plain_api.tsv"))
  rows <- list()
  for (line in lines) {
    f <- strsplit(line, "\t", fixed = TRUE)[[1]]
    name <- sub("\\(.*", "", f[1])
    if (grepl("DEFAULT.", f[1], fixed = TRUE)) next
    if (grepl("_with$", name) || !grepl("^Ok\\([-+0-9.eE]+\\)$", f[2])) next
    if (!any(paste0(name, c("_budget", "_batch")) %in% getNamespaceExports("ricemathagn"))) next
    text <- sub("^[^(]+\\((.*)\\)$", "\\1", f[1])
    pieces <- strsplit(text, ", ", fixed = TRUE)[[1]]
    args <- lapply(pieces, function(x) {
      if (grepl("::", x, fixed = TRUE)) sub("^angstrom", "", tolower(sub(".*::", "", x))) else as.numeric(x)
    })
    rows[[length(rows) + 1L]] <- list(name = name, args = args,
                                     value = as.numeric(sub("^Ok\\((.*)\\)$", "\\1", f[2])))
  }
  rows
}

test_that("all budget and batch names replay plain oracle calls", {
  ns <- asNamespace("ricemathagn")
  covered <- character()
  for (row in plain_rows()) {
    for (suffix in c("_budget", "_batch")) {
      name <- paste0(row$name, suffix)
      fn <- get0(name, ns, inherits = FALSE)
      if (is.null(fn)) next
      result <- do.call(fn, row$args)
      if (suffix == "_budget") {
        expect_equal(result$value, row$value, tolerance = 1e-12, info = name)
        expect_equal(result$from_inputs, 0, info = name)
        expect_equal(result$total, sqrt(result$from_settings^2 + result$scatter^2), info = name)
        # Nonzero input errors exercise the measured C arguments and separate columns.
        numeric_names <- names(formals(fn))[seq_along(row$args)][vapply(row$args, is.numeric, TRUE)]
        args <- row$args
        args$std_dev <- setNames(lapply(row$args[vapply(row$args, is.numeric, TRUE)], function(x) abs(x) / 100), numeric_names)
        uncertain <- do.call(fn, args)
        plain <- do.call(get(row$name, ns), args)
        expect_equal(uncertain$value, plain$value)
        expect_equal(sqrt(uncertain$from_inputs^2 + uncertain$from_settings^2), plain$std_dev)
        expect_equal(uncertain$total^2, uncertain$from_inputs^2 + uncertain$from_settings^2 + uncertain$scatter^2)
      } else {
        expect_equal(result, row$value, tolerance = 1e-12, info = name)
        args <- row$args
        # C batch arrays are all numeric inputs except the four DPL controls.
        arrays <- which(vapply(args, is.numeric, TRUE))
        if (startsWith(name, "double_power_law")) arrays <- 1L
        for (j in arrays) args[[j]] <- rep(args[[j]], 3)
        expect_equal(do.call(fn, args), rep(row$value, 3), tolerance = 1e-12, info = name)
        for (j in arrays) args[[j]] <- numeric()
        expect_length(do.call(fn, args), 0)

      }
      covered <- union(covered, name)
    }
  }
  # Keyed budgets and virial batch use the named calibration fixtures.
  for (file in c("bolometric", "virial", "scaling", "xray_radio")) {
    for (i in seq_len(nrow(data <- fixture(file)))) {
      row <- data[i, ]
      for (suffix in c("_budget", "_batch")) {
        name <- paste0(row[["function"]], suffix)
        fn <- get0(name, ns, inherits = FALSE)
        if (is.null(fn) || !"set_key" %in% names(formals(fn)) || row$set %in% c("-", "custom")) next
        argcol <- intersect(c("args", "arguments"), names(row))[1]
        args <- c(list(row$set), as.list(nums(row[[argcol]])))
        result <- do.call(fn, args)
        value <- if (suffix == "_budget") result$value else result
        expect_equal(value, row$value, tolerance = 1e-12, info = name)
        if (suffix == "_budget") {
          sdcol <- intersect(c("settings_sd", "std_dev"), names(row))[1]
          expect_equal(result$from_settings, row[[sdcol]], tolerance = 1e-12, info = name)
        }
        covered <- union(covered, name)
      }
    }
  }
  # Class fixtures store the Rust enum names.
  lines <- readLines(root("tests", "data", "plain_api.tsv"))
  for (base in c("nii_class", "sii_class", "oi_class")) {
    line <- lines[startsWith(lines, paste0(base, "("))]
    expect_length(line, 1)
    f <- strsplit(line, "\t", fixed = TRUE)[[1]]
    args <- as.numeric(strsplit(sub("^[^(]+\\((.*)\\)$", "\\1", f[1]), ", ", fixed = TRUE)[[1]])
    result <- do.call(get(paste0(base, "_batch"), ns), as.list(args))
    want <- tolower(sub("^Ok\\((.*)\\)$", "\\1", f[2]))
    expect_equal(result, want, info = base)
    covered <- union(covered, paste0(base, "_batch"))
  }
  expected <- grep("_(budget|batch)$", getNamespaceExports("ricemathagn"), value = TRUE)
  expect_setequal(covered, expected)
})

test_that("record and array results replay the generated fixtures", {
  data <- fixture("outflow")
  for (i in which(data$kind %in% c("profile", "gauss"))) {
    a <- nums(data$arguments[i])
    if (data$kind[i] == "profile") {
      half <- length(a) / 2L
      got <- profile_velocities(a[seq_len(half)], a[half + seq_len(half)])
    } else {
      got <- gaussian_sum_velocities(matrix(a, ncol = 3, byrow = TRUE))
    }
    expect_equal(unname(got[seq_len(5)]), nums(data$values[i]), tolerance = 1e-12)
  }
  # Record fixtures in plain_api carry field names and array arguments.
  lines <- readLines(root("tests", "data", "plain_api.tsv"))
  for (name in c("double_power_law_mag_parameters", "one_over_va_density", "binned_density")) {
    line <- lines[startsWith(lines, paste0(name, "("))]
    expect_length(line, 1)
    f <- strsplit(line, "\t", fixed = TRUE)[[1]]
    text <- sub("^[^(]+\\((.*)\\)$", "\\1", f[1])
    # Turn Rust slice syntax into delimited groups, then decode the numbers.
    text <- gsub("&\\[([^]]+)\\]", "{\\1}", text)
    pieces <- regmatches(text, gregexpr("\\{[^}]*\\}|[-+0-9.eE]+", text))[[1]]
    args <- lapply(pieces, function(x) as.numeric(strsplit(gsub("[{}]", "", x), ", ", fixed = TRUE)[[1]]))
    got <- do.call(get(name), args)
    fields <- regmatches(f[2], gregexpr("[a-z_]+: [-+0-9.eE]+", f[2]))[[1]]
    want <- as.numeric(sub(".*: ", "", fields))
    expect_equal(unname(got), want, tolerance = 1e-12, info = name)
  }
})

test_that("fraction settings replay config fractions and validate copies", {
  lines <- readLines(root("spec", "config_cases.tsv"))
  lines <- lines[grepl("^f0[123]\\t", lines)]
  for (line in lines) {
    f <- strsplit(line, "\t", fixed = TRUE)[[1]]
    assignment <- strsplit(unescape(f[3]), "\n", fixed = TRUE)[[1]][2]
    key <- trimws(sub(":.*", "", assignment))
    fraction <- strsplit(gsub('"', "", trimws(sub("^[^:]+:", "", assignment))), "/", fixed = TRUE)[[1]]
    s <- settings_set_fraction(settings(), key, fraction[1], fraction[2])
    want <- as.numeric(strsplit(sub(".*=", "", f[5]), " ", fixed = TRUE)[[1]])
    expect_equal(unname(settings_get(key, s)), want)
    expect_true(settings_validate(s))
  }
  expect_true(settings_validate())
  expect_error(settings_set_fraction(settings(), "radiative_efficiency", "1", "0"), class = "ricemath_agn_error")
  expect_error(settings_set_fraction(settings(), "radiative_efficiency", "9223372036854775808", "1"), class = "ricemath_agn_error")
  expect_error(settings_set_fraction(settings(), "radiative_efficiency", 1.5, 2), class = "ricemath_agn_error")
})

test_that("array calls reject mismatches and expose the failed row", {
  expect_error(eddington_ratio_batch(1, c(1, 2)), class = "ricemath_agn_error")
  err <- tryCatch(eddington_ratio_batch(c(1, -1), c(1, 1)), ricemath_agn_error = identity)
  expect_s3_class(err, "ricemath_agn_error")
  expect_equal(err$index, 2)
  expect_length(eddington_ratio_batch(numeric(), numeric()), 0)
  expect_error(gaussian_sum_velocities(matrix(1, ncol = 2)), class = "ricemath_agn_error")
  expect_error(profile_velocities(c(1, 2), 1), class = "ricemath_agn_error")
  expect_error(binned_density(-1, c(1, 2), c(1, 1)), class = "ricemath_agn_error")
  expect_error(one_over_va_density(numeric(), 1), class = "ricemath_agn_error")
})
