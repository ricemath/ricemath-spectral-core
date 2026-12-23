# Given std_dev, when a _u form runs, then the values equal the plain form and the uncertainty has
# the right shape. Given input the C library rejects, then R gets an error and the process lives.
library(ricemathspectralcore)

x <- c(1 + 2i, 3 - 1i, -2 + 0.5i, 0.25 + 4i)

test_that("the complex _u forms keep the values and add a variance matrix", {
  s <- 0.1
  calls <- list(
    function(...) dft_direct(x, ...), function(...) fft(x, ...),
    function(...) fftn(x, c(2, 2), c(0, 1), ...), function(...) transform_axes(x, c(2, 2), c("fft", "dct2"), ...),
    function(...) fft_batch(x, c(0, 1, 4), ...)
  )
  for (f in calls) {
    plain <- f()
    u <- f(std_dev = s)
    expect_equal(u$value, plain)
    expect_equal(dim(u$variance), c(4L, 3L))
    expect_equal(colnames(u$variance), c("re", "im", "covariance"))
    expect_true(all(u$variance[, c("re", "im")] >= 0))
  }
  expect_equal(fft(x, std_dev = rep(s, 4)), fft(x, std_dev = s))
})

test_that("the variance of a sum of independent errors is exact", {
  for (s in c(1 + 0i, 0 + 1i, 1 + 1i)) {
    u <- fft(c(1, 1, 1, 1), std_dev = s)
    total <- 4 * (Re(s)^2 + Im(s)^2)
    expect_equal(u$variance[, "re"] + u$variance[, "im"], rep(total, 4))
  }
  expect_equal(fft(c(1, 1, 1, 1), std_dev = 1), fft(c(1, 1, 1, 1), std_dev = 1 + 0i))
})

test_that("the real _u forms return a value and a std_dev", {
  r <- rfft(c(1, 2, 3, 4), std_dev = 0.5)
  expect_equal(r$value, rfft(c(1, 2, 3, 4)))
  expect_equal(dim(r$variance), c(3L, 3L))
  d <- real_transform(c(1, 2, 3), "dct2", std_dev = 0.5)
  expect_equal(d$value, real_transform(c(1, 2, 3), "dct2"))
  expect_length(d$std_dev, 3)
  expect_true(all(d$std_dev > 0))
  i <- irfft(c(10, -2 + 2i, -2), std_dev = 0.5)
  expect_equal(i$value, c(1, 2, 3, 4))
  expect_length(i$std_dev, 4)
})

rejects <- function(expr, name, kind = "invalid-input") {
  e <- tryCatch(expr, spectral_error = function(e) e)
  expect_s3_class(e, "spectral_error")
  expect_equal(e$name, name)
  expect_equal(e$kind, kind)
  expect_true(nzchar(e$reason))
}

test_that("rejected input gives an R error with kind, name and reason", {
  rejects(fft(1, norm = "x"), "norm")
  rejects(fft(1, direction = "up"), "direction")
  rejects(fft(complex(real = Inf, imaginary = 0)), "x")
  rejects(fft("a"), "x")
  rejects(real_transform(c(1, 2), "dct9"), "kind")
  rejects(fftn(c(1, 2, 3), 2, 0), "x", "length")
  rejects(fftn(c(1, 2), 2, -1), "axes")
  rejects(polar(0i, c(1, 1, 0)), "value")
  rejects(polar(1i, c(1, 1)), "variance")
  rejects(fft(c(1, 2), std_dev = c(-1, 1)), "std_dev")
  expect_error(fft(1, norm = "x"), "norm")
})

test_that("many rejected calls do not stop or leak the process", {
  for (i in 1:300) rejects(fft(c(1, 2), std_dev = c(-1, 1)), "std_dev")
  expect_equal(fft(c(1, 2)), c(3 + 0i, -1 + 0i))
})

test_that("empty Fourier input gives a length error and later calls work", {
  # Given empty samples, when the C transform rejects them, then R keeps the length error.
  for (s in list(NULL, numeric(0))) {
    rejects(fft(numeric(0), std_dev = s), "x", "length")
    rejects(rfft(numeric(0), std_dev = s), "x", "length")
  }
  expect_equal(fft(c(1, 2)), c(3 + 0i, -1 + 0i))
  expect_equal(rfft(c(1, 2)), c(3 + 0i, -1 + 0i))
})
