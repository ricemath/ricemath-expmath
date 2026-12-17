# Replay of the cases of the repository's own test fixtures (tests/fixtures/cases.tsv).
# RICEMATH_FIXTURES names the fixture folder; the default is the folder of this repository.

fixture_dir <- function() {
  env <- Sys.getenv("RICEMATH_FIXTURES", "")
  if (nzchar(env)) env else normalizePath(file.path("..", "..", "..", "tests", "fixtures"), mustWork = FALSE)
}

parse_number <- function(s) {
  switch(s, nan = NaN, inf = Inf, `-inf` = -Inf, as.numeric(s))
}

parse_args <- function(s) {
  if (s == "-") numeric(0) else vapply(strsplit(s, ",", fixed = TRUE)[[1]], parse_number, 0, USE.NAMES = FALSE)
}

# Call the R function of a fixture row; the answer has the index layout of the fixture.
call_row <- function(fn, a) {
  library(ricemathexpmath)
  switch(fn,
    cf_terms = {
      r <- cf_terms(a[1], a[2])
      c(length(r$terms), as.numeric(r$complete), r$terms)
    },
    convergents = {
      r <- convergents(a[-(1:2)], a[1], a[2])
      c(r$p, r$q)
    },
    cf_value = cf_value(a),
    best_rational = best_rational(a[1], a[2]),
    rational_within = rational_within(a[1], a[2]),
    sqrt_cf = {
      r <- sqrt_cf(a[1], a[2])
      c(r$a0, r$period, r$terms)
    },
    pell = pell(a[1]),
    pade = {
      r <- pade(a[-(1:3)], a[1], a[2], a[3])
      c(r$num, r$den)
    },
    pade_eval = {
      # The row gives the degrees; a polynomial of degree d has d + 1 factors.
      nl <- a[1] + 1
      dl <- a[2] + 1
      pade_eval(a[2 + seq_len(nl)], a[2 + nl + seq_len(dl)], a[length(a)])
    },
    pslq = {
      x <- a[-(1:2)]
      r <- pslq(x, a[1], a[2], length(x))
      c(r$relation, r$iterations)
    },
    lll_reduce = {
      r <- lll_reduce(a[-1], a[1])
      c(r$swaps, r$basis)
    },
    find_poly = find_poly(a[4], a[1], a[2], a[3] + 1),
    identify_linear = identify_linear(a[4], a[-(1:4)], a[1], a[2], a[3]),
    constant = constant(a[1]),
    constant_dd = constant_dd(a[1])
  )
}

check_number <- function(got, row) {
  o <- row$o
  if (grepl("^-?[0-9]+$", o)) {
    # R holds every number as a double, so compare with the nearest double.
    return(identical(as.double(got), as.numeric(o)))
  }
  want <- parse_number(o)
  scale <- parse_number(row$scale)
  bound <- parse_number(row$k) * 2^-52 * scale
  if (scale == 0) identical(got, want) else abs(got - want) <= bound
}

load_rows <- function(name) {
  path <- file.path(fixture_dir(), name)
  skip_if_not(file.exists(path), "fixture file not found")
  lines <- readLines(path)
  lines <- lines[!startsWith(lines, "#") & nzchar(lines)]
  utils::read.delim(text = lines, colClasses = "character", na.strings = character(0), quote = "", comment.char = "")
}

replay <- function(rows) {
  seen <- list()
  failures <- character(0)
  checked <- 0L
  for (i in seq_len(nrow(rows))) {
    row <- rows[i, ]
    key <- paste(row$`function`, row$case)
    # The package does not take whole numbers above 2^53: an R double cannot hold them all.
    if (row$`function` %in% c("sqrt_cf", "pell") && parse_args(row$args)[1] > 2^53) next
    if (is.null(seen[[key]])) {
      a <- parse_args(row$args)
      if (row$`function` == "pslq" && startsWith(row$error, "InvalidInput:rel")) {
        # The row gives no room size for the relation: use one entry less than the inputs.
        res <- tryCatch(
          ricemathexpmath:::rm_value(.Call(ricemathexpmath:::rm_r_pslq, a[-(1:2)], a[1], a[2], length(a) - 3)),
          error = function(e) e
        )
      } else {
        res <- tryCatch(call_row(row$`function`, a), error = function(e) e)
      }
      seen[[key]] <- list(res)
    }
    res <- seen[[key]][[1]]
    index <- as.integer(row$index) + 1L
    ok <- if (row$error != "-") {
      parts <- strsplit(row$error, ":", fixed = TRUE)[[1]]
      # The fixtures write InvalidInput; the C library writes invalid_input.
      kind <- tolower(gsub("([a-z])([A-Z])", "\\1_\\2", parts[1]))
      inherits(res, "ricemath_error") && identical(res$kind, kind) &&
        (length(parts) < 2L || identical(res$field, parts[2]))
    } else if (inherits(res, "error")) {
      FALSE
    } else {
      index <= length(res) && check_number(res[index], row)
    }
    checked <- checked + 1L
    if (!isTRUE(ok)) failures <- c(failures, paste(row$`function`, row$case, row$index, row$error))
  }
  list(checked = checked, failures = failures)
}

test_that("every row of cases.tsv replays", {
  out <- replay(load_rows("cases.tsv"))
  expect_gt(out$checked, 900)
  expect_equal(out$failures, character(0))
})
