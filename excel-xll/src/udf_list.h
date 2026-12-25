/*
 * The user-defined functions. One line each: RM_UDF(c_name, ID, shape, argument names, help).
 * The C export is rm_spectralcore_<c_name>; the Excel name is SPECTRALCORE.<ID>.
 * Shapes (the type text of the registration):
 *   VAL_VAR: 2 ranges, one row of 4 numbers back.   XDN: range, 2 whole numbers, n rows of 2.
 *   XSDN: 2 ranges, 2 whole numbers, n rows of 5.    LEN: 1 whole number, 1 number back.
 * The other shapes are named for their arguments; their type texts are below.
 * Every function is thread safe ($).
 * This file has no include guard: it is expanded more than once.
 */
#ifndef RM_XLL_TYPE_VAL_VAR
#define RM_XLL_TYPE_VAL_VAR "QQQ$"
#define RM_XLL_TYPE_XDN "QQBB$"
#define RM_XLL_TYPE_XSDN "QQQBB$"
#define RM_XLL_TYPE_LEN "QB$"
#define RM_XLL_TYPE_NFL "QB$"
#define RM_XLL_TYPE_RSL "QBB$"
#define RM_XLL_TYPE_SAL "QQQ$"
#define RM_XLL_TYPE_KSL "QQQ$"
#define RM_XLL_TYPE_OFL "QQ$"
#define RM_XLL_TYPE_FFT "QQBB$"
#define RM_XLL_TYPE_FFTU "QQQBB$"
#define RM_XLL_TYPE_BAT "QQQBB$"
#define RM_XLL_TYPE_BATU "QQQQBB$"
#define RM_XLL_TYPE_FFTN "QQQQBB$"
#define RM_XLL_TYPE_FFTNU "QQQQQQ$"
#define RM_XLL_TYPE_TAX "QQQQB$"
#define RM_XLL_TYPE_TAXU "QQQQQB$"
#define RM_XLL_TYPE_SHIFT "QQQQ$"
#define RM_XLL_TYPE_RFFT "QQB$"
#define RM_XLL_TYPE_RFFTU "QQQB$"
#define RM_XLL_TYPE_IRFFT "QQB$"
#define RM_XLL_TYPE_IRFFTU "QQQB$"
#define RM_XLL_TYPE_REAL "QQBB$"
#define RM_XLL_TYPE_REALU "QQQBB$"
#define RM_XLL_TYPE_RFFTN "QQQQB$"
#define RM_XLL_TYPE_RFFTNU "QQQQQB$"
#define RM_XLL_TYPE_IRFFTN "QQQQB$"
#define RM_XLL_TYPE_IRFFTNU "QQQQQB$"
#define RM_XLL_TYPE_HART "QQB$"
#define RM_XLL_TYPE_HARTU "QQQB$"
#define RM_XLL_TYPE_WALSH "QQBB$"
#define RM_XLL_TYPE_MDCT "QQQ$"
#define RM_XLL_TYPE_IMDCT "QQQ$"
#define RM_XLL_TYPE_FREQ "QBB$"
#define RM_XLL_TYPE_RFREQ "QBB$"
#endif

RM_UDF(polar, POLAR, VAL_VAR, "value,variance",
       "Amplitude, its std dev, phase and its std dev (phase in radian) of a complex value. "
       "value: 2 cells (re, im). variance: 3 cells (var re, var im, covariance).")
RM_UDF(dft_direct, DFT_DIRECT, XDN, "x,direction,norm",
       "Direct DFT of complex samples (n rows of re, im). direction: 0 forward, 1 inverse. "
       "norm: 0 backward, 1 ortho, 2 forward.")
RM_UDF(dft_direct_u, DFT_DIRECT_U, XSDN, "x,std_dev,direction,norm",
       "Direct DFT with exact variances: n rows of re, im, var re, var im, covariance. "
       "std_dev: 1 cell for all values, or 2 cells for each sample (same units as x).")
RM_UDF(fft_scratch_len, FFT_SCRATCH_LEN, LEN, "n",
       "Number of complex values of scratch space that an FFT of n samples needs.")

RM_UDF(next_fast_len, NEXT_FAST_LEN, NFL, "n", "Smallest length of at least n that the FFT handles fast (n up to 2^53).")
RM_UDF(fft, FFT, FFT, "x,direction,norm",
       "FFT of complex samples (n rows of re, im). direction: 0 forward, 1 inverse. "
       "norm: 0 backward, 1 ortho, 2 forward.")
RM_UDF(fft_u, FFT_U, FFTU, "x,std_dev,direction,norm",
       "FFT with exact variances: n rows of re, im, var re, var im, covariance. "
       "std_dev: 1 cell for all values, or 2 cells for each sample (same units as x).")
RM_UDF(rfft, RFFT, RFFT, "x,norm",
       "FFT of n real samples: n/2+1 rows of re, im. norm: 0 backward, 1 ortho, 2 forward.")
RM_UDF(rfft_u, RFFT_U, RFFTU, "x,std_dev,norm",
       "FFT of real samples with exact variances: n/2+1 rows of re, im, var re, var im, covariance. "
       "std_dev: 1 cell for all samples, or 1 cell for each sample (same units as x).")
RM_UDF(irfft, IRFFT, IRFFT, "x,norm",
       "Inverse FFT of n/2+1 bins (rows of re, im) to n real samples (n even). "
       "norm: 0 backward, 1 ortho, 2 forward.")
RM_UDF(irfft_u, IRFFT_U, IRFFTU, "x,std_dev,norm",
       "Inverse real FFT with uncertainty: n rows of sample and std dev (n even). "
       "std_dev: 1 cell for all bins, or 2 cells for each bin (same units as x).")
RM_UDF(fftn_scratch_len, FFTN_SCRATCH_LEN, SAL, "shape,axes",
       "Number of complex values of scratch space that FFTN needs. shape: sizes; axes: axis numbers.")
RM_UDF(fftn, FFTN, FFTN, "x,shape,axes,direction,norm",
       "FFT along some axes of an array (row-major, n rows of re, im). shape: size of each axis. "
       "axes: the axes to transform. direction: 0 forward, 1 inverse. norm: 0 backward, 1 ortho, 2 forward.")
RM_UDF(fftn_u, FFTN_U, FFTNU, "x,std_dev,shape,axes,direction_norm",
       "FFTN with exact variances: n rows of re, im, var re, var im, covariance. "
       "direction_norm: 2 cells (direction, norm). std_dev: 1 cell for all, or 2 cells for each sample.")
RM_UDF(fftfreq, FFTFREQ, FREQ, "n,spacing",
       "Frequencies of an FFT of n samples with the given sample spacing (in the unit of time): n rows.")
RM_UDF(rfftfreq, RFFTFREQ, RFREQ, "n,spacing",
       "Frequencies of an FFT of n real samples with the given sample spacing: n/2+1 rows.")
RM_UDF(fftshift, FFTSHIFT, SHIFT, "x,shape,axes",
       "Moves the zero frequency to the centre along the axes. x: n rows of re, im. shape: sizes of the axes.")
RM_UDF(ifftshift, IFFTSHIFT, SHIFT, "x,shape,axes",
       "Undoes FFTSHIFT along the axes. x: n rows of re, im. shape: sizes of the axes.")
RM_UDF(real_scratch_len, REAL_SCRATCH_LEN, RSL, "n,kind",
       "Number of complex values of scratch space for a real transform of n samples. "
       "kind: 0 to 3 DCT 1 to 4, 4 to 7 DST 1 to 4, 8 to 11 DCT 5 to 8, 12 to 15 DST 5 to 8.")
RM_UDF(real_transform, REAL_TRANSFORM, REAL, "x,kind,norm",
       "Cosine or sine transform of n real samples. kind: 0 to 3 DCT 1 to 4, 4 to 7 DST 1 to 4, 8 to 11 DCT 5 to 8, 12 to 15 DST 5 to 8. "
       "norm: 0 backward, 1 ortho, 2 forward.")
RM_UDF(inverse_real_transform, INVERSE_REAL_TRANSFORM, REAL, "x,kind,norm",
       "Inverse of REAL_TRANSFORM for the same kind and norm. kind: 0 to 3 DCT 1 to 4, 4 to 7 DST 1 to 4, 8 to 11 DCT 5 to 8, 12 to 15 DST 5 to 8.")
RM_UDF(real_transform_u, REAL_TRANSFORM_U, REALU, "x,std_dev,kind,norm",
       "REAL_TRANSFORM with uncertainty: n rows of value and std dev. "
       "std_dev: 1 cell for all samples, or 1 cell for each sample (same units as x).")
RM_UDF(transform_axes_scratch_len, TRANSFORM_AXES_SCRATCH_LEN, KSL, "shape,kinds",
       "Number of complex values of scratch space for TRANSFORM_AXES. "
       "kinds: one item for each axis: 0 none, 1 forward FFT, 2 inverse FFT, 3 plus a real kind (0 to 7).")
RM_UDF(transform_axes, TRANSFORM_AXES, TAX, "x,shape,kinds,norm",
       "A different transform on each axis (n rows of re, im). kinds: 0 none, 1 forward FFT, 2 inverse FFT, "
       "3 plus a real kind (0 to 7). norm: 0 backward, 1 ortho, 2 forward.")
RM_UDF(transform_axes_u, TRANSFORM_AXES_U, TAXU, "x,std_dev,shape,kinds,norm",
       "TRANSFORM_AXES with exact variances: n rows of re, im, var re, var im, covariance. "
       "std_dev: 1 cell for all, or 2 cells for each sample (same units as x).")
RM_UDF(fft_batch_scratch_len, FFT_BATCH_SCRATCH_LEN, OFL, "offsets",
       "Number of complex values of scratch space for FFT_BATCH. offsets: start of each row, then the end.")
RM_UDF(fft_batch, FFT_BATCH, BAT, "x,offsets,direction,norm",
       "FFT of each row of unequal length (n rows of re, im). offsets: start of each row, then n. "
       "direction: 0 forward, 1 inverse. norm: 0 backward, 1 ortho, 2 forward.")
RM_UDF(fft_batch_u, FFT_BATCH_U, BATU, "x,std_dev,offsets,direction,norm",
       "FFT_BATCH with exact variances: n rows of re, im, var re, var im, covariance. "
       "std_dev: 1 cell for all, or 2 cells for each sample (same units as x).")
RM_UDF(rfftn, RFFTN, RFFTN, "x,shape,axes,norm",
       "FFT of real samples along some axes (row-major): rows of re, im of the half spectrum, "
       "where the last axis keeps n/2+1 values. norm: 0 backward, 1 ortho, 2 forward.")
RM_UDF(rfftn_u, RFFTN_U, RFFTNU, "x,std_dev,shape,axes,norm",
       "RFFTN with exact variances: rows of re, im, var re, var im, covariance. "
       "std_dev: 1 cell for all samples, or 1 cell for each sample (same units as x).")
RM_UDF(irfftn, IRFFTN, IRFFTN, "x,shape,axes,norm",
       "Inverse of RFFTN: real samples (one row each). x: rows of re, im of the half spectrum. "
       "shape: sizes of the real result. norm: 0 backward, 1 ortho, 2 forward.")
RM_UDF(irfftn_u, IRFFTN_U, IRFFTNU, "x,std_dev,shape,axes,norm",
       "IRFFTN with uncertainty: rows of sample and std dev. "
       "std_dev: 1 cell for all bins, or 2 cells for each bin (same units as x).")
RM_UDF(hartley, HARTLEY, HART, "x,norm",
       "Hartley transform of n real samples. norm: 0 backward, 1 ortho, 2 forward.")
RM_UDF(inverse_hartley, INVERSE_HARTLEY, HART, "x,norm",
       "Inverse of HARTLEY for the same norm.")
RM_UDF(hartley_u, HARTLEY_U, HARTU, "x,std_dev,norm",
       "HARTLEY with uncertainty: n rows of value and std dev. "
       "std_dev: 1 cell for all samples, or 1 cell for each sample (same units as x).")
RM_UDF(mdct, MDCT, MDCT, "x,window",
       "Modified cosine transform of 2N real samples to N values. window: 2N values.")
RM_UDF(imdct, IMDCT, IMDCT, "x,window",
       "Inverse of MDCT: N values to 2N windowed samples. window: 2N values.")
RM_UDF(walsh_hadamard, WALSH_HADAMARD, WALSH, "x,order,norm",
       "Walsh-Hadamard transform of n real samples (n a power of 2). order: 0 natural, 1 sequency. "
       "norm: 0 backward, 1 ortho, 2 forward.")
RM_UDF(inverse_walsh_hadamard, INVERSE_WALSH_HADAMARD, WALSH, "x,order,norm",
       "Inverse of WALSH_HADAMARD for the same order and norm.")
