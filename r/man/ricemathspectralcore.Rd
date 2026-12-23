\name{ricemathspectralcore}
\alias{ricemathspectralcore}
\alias{dft_direct}
\alias{fft}
\alias{rfft}
\alias{irfft}
\alias{real_transform}
\alias{inverse_real_transform}
\alias{fftn}
\alias{transform_axes}
\alias{fft_batch}
\alias{fftfreq}
\alias{rfftfreq}
\alias{fftshift}
\alias{ifftshift}
\alias{next_fast_len}
\alias{polar}
\title{Fourier, cosine and sine transforms with exact output uncertainties}
\usage{
dft_direct(x, direction = "forward", norm = "backward", std_dev = NULL)
fft(x, direction = "forward", norm = "backward", std_dev = NULL)
rfft(x, norm = "backward", std_dev = NULL)
irfft(x, norm = "backward", n = NULL, std_dev = NULL)
real_transform(x, kind, norm = "backward", std_dev = NULL)
inverse_real_transform(x, kind, norm = "backward")
fftn(x, shape, axes, direction = "forward", norm = "backward", std_dev = NULL)
transform_axes(x, shape, kinds, norm = "backward", std_dev = NULL)
fft_batch(x, offsets, direction = "forward", norm = "backward", std_dev = NULL)
fftfreq(n, spacing = 1)
rfftfreq(n, spacing = 1)
fftshift(x, shape, axes)
ifftshift(x, shape, axes)
next_fast_len(n)
polar(value, variance)
}
\arguments{
\item{x}{Samples, in any unit. The output has the same unit.}
\item{direction}{"forward" or "inverse".}
\item{norm}{"backward", "ortho" or "forward".}
\item{std_dev}{Optional standard uncertainty of each sample, or one for all.
For complex samples, its real and imaginary parts give the standard uncertainties
of the two parts. A real number gives zero uncertainty for the imaginary part.}
\item{kind}{"dct1" to "dct4" or "dst1" to "dst4".}
\item{kinds}{One name for each axis: "none", "fft", "ifft" or a kind.}
\item{shape}{Length of each axis. The data is in C order.}
\item{axes}{Axes, counted from 0.}
\item{offsets}{Start of each row, and the end of the last row.}
\item{n}{A whole number.}
\item{spacing}{Distance between samples.}
\item{value}{One complex number.}
\item{variance}{Three numbers: variance of the real part, of the imaginary part, covariance.}
}
\value{
The values. With \code{std_dev}, a list with \code{value} and \code{variance} (complex results)
or \code{std_dev} (real results). A rejected input raises an error of class \code{spectral_error}.
}
\description{
The functions call the C library of ricemath-spectral-core and follow the numpy conventions.
}
\examples{
rfft(c(1, 2, 3, 4))
real_transform(c(1, 2, 3), "dct2")
}
