# Given the fixtures of tests/fixtures/values.tsv, when R replays them, then the results match
# the limits that the Rust tests use (a multiple of machine epsilon times the row scale).
library(ricemathspectralcore)

table <- function() {
  path <- test_path("..", "..", "..", "tests", "fixtures", "values.tsv")
  lines <- readLines(path)[-(1:2)]
  lines <- lines[nzchar(lines)]
  rows <- lapply(strsplit(lines, "\t", fixed = TRUE), function(p) {
    p <- c(p, rep("", 5 - length(p)))
    list(fn = p[1], args = strsplit(p[2], ";", fixed = TRUE)[[1]], value = nums(p[4]),
         scale = if (nzchar(p[5])) as.numeric(p[5]) else 1)
  })
  rows
}
nums <- function(s) if (nzchar(s)) as.numeric(strsplit(s, ",", fixed = TRUE)[[1]]) else numeric(0)
pairs <- function(v) complex(real = v[seq(1, length(v), 2)], imaginary = v[seq(2, length(v), 2)])
flat <- function(z) as.vector(rbind(Re(z), Im(z)))

near <- function(got, want, eps, scale) {
  expect_length(got, length(want))
  expect_lte(max(abs(got - want)), eps * .Machine$double.eps * scale)
}

rows_of <- function(fn) Filter(function(r) r$fn == fn, table())

test_that("dft and fft replay the fixtures", {
  rows <- rows_of("dft")
  expect_gt(length(rows), 50)
  for (r in rows) {
    x <- pairs(nums(r$args[3]))
    near(flat(dft_direct(x, r$args[1], r$args[2])), r$value, 8, r$scale)
    near(flat(fft(x, r$args[1], r$args[2])), r$value, 16, r$scale)
  }
})

test_that("rfft replays the fixtures", {
  for (r in rows_of("rfft")) near(flat(rfft(nums(r$args[1]))), r$value, 16, r$scale)
})

test_that("real_transform replays the fixtures and the inverse returns the input", {
  rows <- rows_of("real_transform")
  expect_gt(length(rows), 20)
  for (r in rows) {
    x <- nums(r$args[2])
    near(real_transform(x, r$args[1]), r$value, 48, r$scale)
    back <- inverse_real_transform(real_transform(x, r$args[1]), r$args[1])
    expect_lte(max(abs(back - x)), 1e-9 * max(1, r$scale))
  }
})

test_that("fftn and transform_axes replay the fixtures", {
  for (r in rows_of("fftn")) {
    out <- fftn(pairs(nums(r$args[3])), nums(r$args[1]), nums(r$args[2]))
    near(flat(out), r$value, 16, r$scale)
  }
  for (r in rows_of("mixed")) {
    out <- transform_axes(pairs(nums(r$args[3])), nums(r$args[1]), strsplit(r$args[2], ",", fixed = TRUE)[[1]])
    near(flat(out), r$value, 16, r$scale)
  }
})

test_that("frequency helpers and next_fast_len replay the fixtures", {
  for (r in rows_of("fftfreq")) expect_equal(fftfreq(as.numeric(r$args[1]), as.numeric(r$args[2])), r$value)
  for (r in rows_of("rfftfreq")) expect_equal(rfftfreq(as.numeric(r$args[1]), as.numeric(r$args[2])), r$value)
  for (r in rows_of("next_fast_len")) expect_equal(next_fast_len(as.numeric(r$args[1])), r$value[1])
})

test_that("polar replays the fixtures", {
  rows <- rows_of("polar")
  expect_gt(length(rows), 5)
  for (r in rows) {
    v <- as.numeric(r$args)
    got <- unname(polar(complex(real = v[1], imaginary = v[2]), v[3:5]))
    expect_lte(max(abs(got - r$value) / (1 + abs(r$value))), 1e-14)
  }
})

test_that("fft_batch and the shifts agree with the C results", {
  expect_equal(fft_batch(c(1, 2, 3), c(0, 1, 3)), c(1 + 0i, 5 + 0i, -1 + 0i))
  expect_equal(fftshift(c(0, 1, 2, 3), 4, 0), c(2, 3, 0, 1) + 0i)
  expect_equal(ifftshift(c(2, 3, 0, 1), 4, 0), c(0, 1, 2, 3) + 0i)
  expect_equal(irfft(c(10, -2 + 2i, -2)), c(1, 2, 3, 4))
})
