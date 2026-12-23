#' Fourier, cosine and sine transforms with exact output uncertainties
#'
#' Each function has the name of the Rust function. A complex number is an R `complex`.
#' Give `std_dev` to get the uncertainty of each output. The call then returns a list.
#' The errors of two samples are independent. Arrays are in C order (the last axis changes
#' fastest) and `axes` count from 0, as in the C library.
#'
#' A function that the library rejects raises an R error of class `spectral_error`. The
#' condition has the fields `kind`, `name` and `reason`.
#'
#' @name ricemathspectralcore
#' @useDynLib ricemathspectralcore
NULL

DIRECTIONS <- c("forward", "inverse")
NORMS <- c("backward", "ortho", "forward")
REAL_KINDS <- c("dct1", "dct2", "dct3", "dct4", "dst1", "dst2", "dst3", "dst4",
                "dct5", "dct6", "dct7", "dct8", "dst5", "dst6", "dst7", "dst8")
WALSH_ORDERS <- c("natural", "sequency")
AXIS_KINDS <- c("none", "fft", "ifft", REAL_KINDS)

spectral_stop <- function(kind, name, reason) {
  cls <- c(if (identical(kind, "overflow")) "spectral_overflow_error", "spectral_error", "error", "condition")
  msg <- if (nzchar(name)) paste0(name, ": ", reason) else reason
  stop(structure(class = cls, list(message = msg, call = NULL, kind = kind, name = name, reason = reason)))
}

# The C wrappers return a character vector of 3 items for a rejected input.
unwrap <- function(r) {
  if (is.character(r)) spectral_stop(r[1], r[2], r[3])
  r
}

choice <- function(value, options, name) {
  if (!is.character(value) || length(value) != 1L || is.na(value) || !(value %in% options)) {
    spectral_stop("invalid-input", name, paste0("must be one of ", paste(options, collapse = ", ")))
  }
  match(value, options) - 1L
}

as_cplx <- function(x, name) {
  if (!(is.numeric(x) || is.complex(x)) || is.object(x)) spectral_stop("invalid-input", name, "must be numbers")
  as.complex(as.vector(x))
}

as_real <- function(x, name) {
  if (!is.numeric(x) || is.object(x)) spectral_stop("invalid-input", name, "must be real numbers")
  as.numeric(as.vector(x))
}

whole <- function(x, name) {
  if (!is.numeric(x) || is.object(x)) spectral_stop("invalid-input", name, "must be whole numbers")
  v <- as.numeric(as.vector(x))
  if (anyNA(v) || any(!is.finite(v)) || any(v < 0) || any(v != floor(v)) || any(v > 2^52)) {
    spectral_stop("invalid-input", name, "must be whole numbers, 0 or more")
  }
  v
}

count <- function(n, name) {
  if (length(n) != 1L) spectral_stop("invalid-input", name, "must be one whole number")
  whole(n, name)
}

# One std_dev for all samples, or one for each sample.
spread <- function(std_dev, n, complex_out) {
  if (is.null(std_dev)) return(NULL)
  s <- if (complex_out) as_cplx(std_dev, "std_dev") else as_real(std_dev, "std_dev")
  if (length(s) == 1L) s <- rep(s, n)
  s
}

variance_matrix <- function(m) {
  dimnames(m) <- list(NULL, c("re", "im", "covariance"))
  m
}

complex_result <- function(r) {
  r <- unwrap(r)
  if (is.null(r[[2]])) r[[1]] else list(value = r[[1]], variance = variance_matrix(r[[2]]))
}

real_result <- function(r) {
  r <- unwrap(r)
  if (is.null(r[[2]])) r[[1]] else list(value = r[[1]], std_dev = r[[2]])
}

#' Discrete Fourier transform by the direct sum, for any length
#'
#' `x` holds samples in any unit; the output has the same unit. `direction` is "forward" or
#' "inverse". `norm` is "backward", "ortho" or "forward" (numpy rules). `std_dev` is one
#' standard uncertainty for each sample, or one for all, in the unit of `x`.
#' @param x Complex or real samples.
#' @param direction "forward" or "inverse".
#' @param norm "backward", "ortho" or "forward".
#' @param std_dev Optional standard uncertainty of the samples. For complex samples,
#'   its real and imaginary parts give the uncertainties of the two parts. A real
#'   number gives zero uncertainty for the imaginary part.
#' @return The values. With `std_dev`: a list with `value` and `variance`, a matrix with the
#'   columns `re`, `im` and `covariance` (variance of the real part, of the imaginary part,
#'   and their covariance).
#' @examples
#' abs(dft_direct(c(1, 2, 3, 4)))
#' @export
dft_direct <- function(x, direction = "forward", norm = "backward", std_dev = NULL) {
  z <- as_cplx(x, "x")
  complex_result(.Call(rm_c_fft, z, spread(std_dev, length(z), TRUE), choice(direction, DIRECTIONS, "direction"),
                       choice(norm, NORMS, "norm"), 0L))
}

#' Fast Fourier transform of any length (numpy conventions)
#' @inheritParams dft_direct
#' @return Like [dft_direct()].
#' @examples
#' abs(fft(c(1, 2, 3, 4)))
#' @export
fft <- function(x, direction = "forward", norm = "backward", std_dev = NULL) {
  z <- as_cplx(x, "x")
  complex_result(.Call(rm_c_fft, z, spread(std_dev, length(z), TRUE), choice(direction, DIRECTIONS, "direction"),
                       choice(norm, NORMS, "norm"), 1L))
}

#' Fourier transform of real samples
#'
#' The output has `length(x) %/% 2 + 1` values.
#' @inheritParams dft_direct
#' @param x Real samples.
#' @param std_dev Optional standard uncertainty (real), in the unit of `x`.
#' @return Like [dft_direct()].
#' @examples
#' rfft(c(1, 2, 3, 4))
#' @export
rfft <- function(x, norm = "backward", std_dev = NULL) {
  v <- as_real(x, "x")
  complex_result(.Call(rm_c_rfft, v, spread(std_dev, length(v), FALSE), choice(norm, NORMS, "norm")))
}

#' Inverse of rfft
#'
#' The output has `n` real values (default `2 * (length(x) - 1)`).
#' @inheritParams dft_direct
#' @param n Length of the output.
#' @return The real values. With `std_dev`: a list with `value` and `std_dev`.
#' @examples
#' irfft(c(10, -2 + 2i, -2))
#' @export
irfft <- function(x, norm = "backward", n = NULL, std_dev = NULL) {
  z <- as_cplx(x, "x")
  nout <- if (is.null(n)) max(0, 2 * (length(z) - 1)) else count(n, "n")
  real_result(.Call(rm_c_irfft, z, spread(std_dev, length(z), TRUE), choice(norm, NORMS, "norm"), nout))
}

#' Cosine or sine transform
#'
#' `kind` is "dct1" to "dct8" or "dst1" to "dst8".
#' @inheritParams rfft
#' @param kind The kind of transform.
#' @return The real values. With `std_dev`: a list with `value` and `std_dev`.
#' @examples
#' real_transform(c(1, 2, 3), "dct2")
#' @export
real_transform <- function(x, kind, norm = "backward", std_dev = NULL) {
  v <- as_real(x, "x")
  real_result(.Call(rm_c_real, v, spread(std_dev, length(v), FALSE), choice(kind, REAL_KINDS, "kind"),
                    choice(norm, NORMS, "norm"), 0L))
}

#' Inverse of real_transform for the same kind and norm
#' @inheritParams real_transform
#' @return The real values.
#' @examples
#' inverse_real_transform(real_transform(c(1, 2, 3), "dct2"), "dct2")
#' @export
inverse_real_transform <- function(x, kind, norm = "backward") {
  v <- as_real(x, "x")
  real_result(.Call(rm_c_real, v, NULL, choice(kind, REAL_KINDS, "kind"), choice(norm, NORMS, "norm"), 1L))
}

#' Fourier transform along some axes of an N-d array in C order
#' @inheritParams dft_direct
#' @param shape Length of each axis. `x` has `prod(shape)` samples, last axis fastest.
#' @param axes The axes to transform, counted from 0.
#' @return Like [dft_direct()].
#' @examples
#' fftn(c(1, 2, 3, 4), c(2, 2), c(0, 1))
#' @export
fftn <- function(x, shape, axes, direction = "forward", norm = "backward", std_dev = NULL) {
  z <- as_cplx(x, "x")
  complex_result(.Call(rm_c_fftn, z, spread(std_dev, length(z), TRUE), whole(shape, "shape"), whole(axes, "axes"),
                       choice(direction, DIRECTIONS, "direction"), choice(norm, NORMS, "norm")))
}

#' A different transform on each axis
#'
#' `kinds` has one name for each axis: "none", "fft", "ifft", "dct1" to "dct8" or "dst1" to "dst8".
#' @inheritParams fftn
#' @param kinds One name for each axis.
#' @return Like [dft_direct()].
#' @examples
#' transform_axes(c(1, 2, 3, 4), c(2, 2), c("fft", "none"))
#' @export
transform_axes <- function(x, shape, kinds, norm = "backward", std_dev = NULL) {
  z <- as_cplx(x, "x")
  if (!is.character(kinds)) spectral_stop("invalid-input", "kinds", "must be names")
  codes <- vapply(kinds, function(k) choice(k, AXIS_KINDS, "kinds"), integer(1), USE.NAMES = FALSE)
  complex_result(.Call(rm_c_axes, z, spread(std_dev, length(z), TRUE), whole(shape, "shape"), as.integer(codes),
                       choice(norm, NORMS, "norm")))
}

#' Fourier transform of rows of unequal length
#'
#' Row `i` is `x[offsets[i] + 1:(offsets[i + 1] - offsets[i])]`. Offsets count from 0.
#' @inheritParams dft_direct
#' @param offsets The start of each row, and the end of the last row.
#' @return Like [dft_direct()].
#' @examples
#' fft_batch(c(1, 2, 3), c(0, 1, 3))
#' @export
fft_batch <- function(x, offsets, direction = "forward", norm = "backward", std_dev = NULL) {
  z <- as_cplx(x, "x")
  complex_result(.Call(rm_c_batch, z, spread(std_dev, length(z), TRUE), whole(offsets, "offsets"),
                       choice(direction, DIRECTIONS, "direction"), choice(norm, NORMS, "norm")))
}

spacing_arg <- function(spacing) {
  if (!is.numeric(spacing) || length(spacing) != 1L) spectral_stop("invalid-input", "spacing", "must be one number")
  as.numeric(spacing)
}

#' The n sample frequencies of a transform, in 1 / (unit of spacing)
#' @param n Number of samples.
#' @param spacing Distance between samples.
#' @return A numeric vector.
#' @examples
#' fftfreq(4)
#' @export
fftfreq <- function(n, spacing = 1) {
  unwrap(.Call(rm_c_freq, count(n, "n"), spacing_arg(spacing), 0L))[[1]]
}

#' The n %/% 2 + 1 frequencies of rfft of n samples
#' @inheritParams fftfreq
#' @return A numeric vector.
#' @examples
#' rfftfreq(4)
#' @export
rfftfreq <- function(n, spacing = 1) {
  unwrap(.Call(rm_c_freq, count(n, "n"), spacing_arg(spacing), 1L))[[1]]
}

shift <- function(x, shape, axes, inverse) {
  z <- as_cplx(x, "x")
  unwrap(.Call(rm_c_shift, z, whole(shape, "shape"), whole(axes, "axes"), inverse))[[1]]
}

#' Move the zero frequency to the centre along axes. Returns a new vector.
#' @inheritParams fftn
#' @return A complex vector.
#' @examples
#' fftshift(c(0, 1, 2, 3), 4, 0)
#' @export
fftshift <- function(x, shape, axes) shift(x, shape, axes, 0L)

#' Inverse of fftshift
#' @inheritParams fftn
#' @return A complex vector.
#' @examples
#' ifftshift(c(2, 3, 0, 1), 4, 0)
#' @export
ifftshift <- function(x, shape, axes) shift(x, shape, axes, 1L)

#' The least length that is at least n and a product of 2, 3 and 5
#' @param n A whole number.
#' @return A number.
#' @examples
#' next_fast_len(1009)
#' @export
next_fast_len <- function(n) unwrap(.Call(rm_c_next_fast_len, count(n, "n")))[[1]]

#' Amplitude and phase with standard uncertainties
#'
#' `variance` is `c(var Re, var Im, covariance)`, in the square of the unit of `value`.
#' A value that is zero within its uncertainty raises a `spectral_error`.
#' @param value One complex number.
#' @param variance Three numbers.
#' @return A named numeric vector: `amplitude`, `amplitude_std_dev`, `phase` (radian),
#'   `phase_std_dev`.
#' @examples
#' polar(3 + 4i, c(0, 0, 0))
#' @export
polar <- function(value, variance) {
  if (length(value) != 1L) spectral_stop("invalid-input", "value", "must be one number")
  z <- as_cplx(value, "value")
  if (!is.numeric(variance) || length(variance) != 3L) spectral_stop("invalid-input", "variance", "must hold 3 numbers")
  out <- unwrap(.Call(rm_c_polar, c(Re(z), Im(z)), as.numeric(variance)))[[1]]
  names(out) <- c("amplitude", "amplitude_std_dev", "phase", "phase_std_dev")
  out
}

#' Fourier transform of a real N-d array along some axes
#'
#' The last axis in `axes` keeps `n %/% 2 + 1` values. `x` has `prod(shape)` real samples,
#' last axis fastest. Give `std_dev` for the variance of each output.
#' @inheritParams fftn
#' @param x Real samples.
#' @param std_dev Optional standard uncertainty (real), in the unit of `x`.
#' @return Like [dft_direct()], on the half spectrum.
#' @examples
#' rfftn(c(1, 2, 3, 4), c(2, 2), c(0, 1))
#' @export
rfftn <- function(x, shape, axes, norm = "backward", std_dev = NULL) {
  v <- as_real(x, "x")
  complex_result(.Call(rm_c_rfftn, v, spread(std_dev, length(v), FALSE), whole(shape, "shape"), whole(axes, "axes"),
                       choice(norm, NORMS, "norm")))
}

#' Inverse of rfftn
#'
#' `shape` is the shape of the real result. Give `std_dev` (complex, like `x`) for the
#' standard uncertainty of each output.
#' @inheritParams rfftn
#' @param x The half spectrum, complex.
#' @return The real values. With `std_dev`: a list with `value` and `std_dev`.
#' @examples
#' irfftn(rfftn(c(1, 2, 3, 4), c(2, 2), c(0, 1)), c(2, 2), c(0, 1))
#' @export
irfftn <- function(x, shape, axes, norm = "backward", std_dev = NULL) {
  z <- as_cplx(x, "x")
  real_result(.Call(rm_c_irfftn, z, spread(std_dev, length(z), TRUE), whole(shape, "shape"), whole(axes, "axes"),
                    choice(norm, NORMS, "norm")))
}

#' Hartley transform of real samples
#'
#' Each output is the sum of `x[j] * (cos(2 pi j k / n) + sin(2 pi j k / n))`.
#' @inheritParams rfft
#' @return The real values. With `std_dev`: a list with `value` and `std_dev`.
#' @examples
#' hartley(c(1, 0, 0, 0))
#' @export
hartley <- function(x, norm = "backward", std_dev = NULL) {
  v <- as_real(x, "x")
  real_result(.Call(rm_c_hartley, v, spread(std_dev, length(v), FALSE), choice(norm, NORMS, "norm"), 0L))
}

#' Inverse of hartley for the same norm
#' @inheritParams rfft
#' @return The real values.
#' @examples
#' inverse_hartley(hartley(c(1, 2, 3, 4)))
#' @export
inverse_hartley <- function(x, norm = "backward") {
  v <- as_real(x, "x")
  real_result(.Call(rm_c_hartley, v, NULL, choice(norm, NORMS, "norm"), 1L))
}

#' Modified cosine transform of a block of 2N samples to N values
#' @param x Real samples, an even count.
#' @param window Real window of the same length as `x`.
#' @return A numeric vector of `length(x) / 2` values.
#' @examples
#' mdct(c(1, 2, 3, 4), c(1, 1, 1, 1))
#' @export
mdct <- function(x, window) {
  unwrap(.Call(rm_c_mdct, as_real(x, "x"), as_real(window, "window"), 0L))[[1]]
}

#' Inverse of mdct: N values to 2N windowed samples
#' @param x Real values, N of them.
#' @param window Real window of `2 * length(x)` values.
#' @return A numeric vector of `2 * length(x)` values.
#' @examples
#' imdct(c(1, 2), c(1, 1, 1, 1))
#' @export
imdct <- function(x, window) {
  unwrap(.Call(rm_c_mdct, as_real(x, "x"), as_real(window, "window"), 1L))[[1]]
}

#' Walsh-Hadamard transform of real samples
#'
#' The count of samples is a power of 2. `order` is "natural" or "sequency".
#' @inheritParams rfft
#' @param order "natural" or "sequency".
#' @return A numeric vector.
#' @examples
#' walsh_hadamard(c(1, 1, 1, 1))
#' @export
walsh_hadamard <- function(x, order = "natural", norm = "backward") {
  unwrap(.Call(rm_c_walsh, as_real(x, "x"), choice(order, WALSH_ORDERS, "order"), choice(norm, NORMS, "norm"), 0L))[[1]]
}

#' Inverse of walsh_hadamard for the same order and norm
#' @inheritParams walsh_hadamard
#' @return A numeric vector.
#' @examples
#' inverse_walsh_hadamard(c(4, 0, 0, 0))
#' @export
inverse_walsh_hadamard <- function(x, order = "natural", norm = "backward") {
  unwrap(.Call(rm_c_walsh, as_real(x, "x"), choice(order, WALSH_ORDERS, "order"), choice(norm, NORMS, "norm"), 1L))[[1]]
}
