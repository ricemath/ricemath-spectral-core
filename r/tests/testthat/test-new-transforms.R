# Given the new transforms, when they are called from R, then the results follow the definitions,
# and input that the library rejects gives a spectral_error. The values follow from the definitions.
library(ricemathspectralcore)

test_that("hartley, walsh_hadamard, mdct and imdct give the expected values and sizes", {
  expect_equal(hartley(c(1, 0, 0, 0)), c(1, 1, 1, 1))
  expect_equal(inverse_hartley(hartley(c(1, 2, 3, 4, 5))), c(1, 2, 3, 4, 5))
  h <- hartley(c(1, 0, 0, 0), std_dev = c(1, 1, 1, 1))
  expect_equal(h$value, c(1, 1, 1, 1))
  expect_equal(h$std_dev, c(2, 2, 2, 2))
  expect_equal(walsh_hadamard(c(1, 1, 1, 1)), c(4, 0, 0, 0))
  w <- walsh_hadamard(c(1, 2, 3, 4), "sequency", "ortho")
  expect_equal(inverse_walsh_hadamard(w, "sequency", "ortho"), c(1, 2, 3, 4))
  block <- mdct(c(1, 2, 3, 4), c(1, 1, 1, 1))
  expect_length(block, 2)
  expect_length(imdct(block, c(1, 1, 1, 1)), 4)
})

test_that("rfftn and irfftn keep the half spectrum and undo each other", {
  half <- rfftn(c(1, 2, 3, 4), c(2, 2), c(0, 1))
  expect_length(half, 4)
  expect_equal(Re(half), c(10, -2, -4, 0))
  expect_equal(irfftn(half, c(2, 2), c(0, 1)), c(1, 2, 3, 4))
  u <- rfftn(c(1, 2, 3, 4), c(2, 2), c(0, 1), std_dev = 1)
  expect_equal(dim(u$variance), c(4, 3))
  v <- irfftn(half, c(2, 2), c(0, 1), std_dev = 1)
  expect_length(v$std_dev, 4)
})

test_that("DCT and DST types V to VIII round trip", {
  for (k in c("dct5", "dct6", "dct7", "dct8", "dst5", "dst6", "dst7", "dst8")) {
    y <- real_transform(c(1, 2, 3, 4), k)
    expect_equal(inverse_real_transform(y, k), c(1, 2, 3, 4), info = k)
  }
})

test_that("bad input gives a spectral_error", {
  expect_error(hartley(numeric(0)), class = "spectral_error")
  expect_error(walsh_hadamard(c(1, 2, 3)), class = "spectral_error")
  expect_error(mdct(c(1, 2, 3), c(1, 1, 1)), class = "spectral_error")
  expect_error(rfftn(c(1, 2, 3, 4), c(2, 2), 5), class = "spectral_error")
  expect_error(walsh_hadamard(c(1, 1), "other"), class = "spectral_error")
})
