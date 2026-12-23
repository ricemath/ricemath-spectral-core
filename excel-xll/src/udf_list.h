/*
 * The user-defined functions. One line each: RM_UDF(c_name, ID, shape, argument names, help).
 * The C export is rm_spectralcore_<c_name>; the Excel name is SPECTRALCORE.<ID>.
 * Shapes (the type text of the registration):
 *   VAL_VAR: 2 ranges, one row of 4 numbers back.   XDN: range, 2 whole numbers, n rows of 2.
 *   XSDN: 2 ranges, 2 whole numbers, n rows of 5.    LEN: 1 whole number, 1 number back.
 * Every function is thread safe ($).
 * This file has no include guard: it is expanded more than once.
 */
#ifndef RM_XLL_TYPE_VAL_VAR
#define RM_XLL_TYPE_VAL_VAR "QQQ$"
#define RM_XLL_TYPE_XDN "QQBB$"
#define RM_XLL_TYPE_XSDN "QQQBB$"
#define RM_XLL_TYPE_LEN "QB$"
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
