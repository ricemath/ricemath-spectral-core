/* Made by tools/gen_php.py from capi/include/ricemath_spectral_core.h. Do not edit. */

typedef struct rm_spectralcore_detail {
int32_t kind;
    char argument[32];
    char reason[64];
} rm_spectralcore_detail;

typedef struct rm_ratio {
int64_t num;
    int64_t den;
} rm_ratio;

typedef struct rm_spectralcore_c64 {
double re;
    double im;
} rm_spectralcore_c64;

typedef struct rm_spectralcore_variance64 {
double re;
    double im;
    double covariance;
} rm_spectralcore_variance64;

typedef struct rm_spectralcore_polar64 {
double amplitude;
    double amplitude_std_dev;
    double phase;
    double phase_std_dev;
} rm_spectralcore_polar64;

typedef struct rm_spectralcore_c32 {
float re;
    float im;
} rm_spectralcore_c32;

typedef struct rm_spectralcore_variance32 {
float re;
    float im;
    float covariance;
} rm_spectralcore_variance32;

typedef struct rm_spectralcore_polar32 {
float amplitude;
    float amplitude_std_dev;
    float phase;
    float phase_std_dev;
} rm_spectralcore_polar32;

int32_t rm_spectralcore_dft_direct(const rm_spectralcore_c64 *x, size_t x_len, int32_t direction, int32_t norm, rm_spectralcore_c64 *out, size_t out_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_dft_direct_f32(const rm_spectralcore_c32 *x, size_t x_len, int32_t direction, int32_t norm, rm_spectralcore_c32 *out, size_t out_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_dft_direct_u(const rm_spectralcore_c64 *x, size_t x_len, const rm_spectralcore_c64 *std_dev, size_t std_dev_len, int32_t direction, int32_t norm, rm_spectralcore_c64 *out, size_t out_len, rm_spectralcore_variance64 *variance, size_t variance_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_dft_direct_u_f32(const rm_spectralcore_c32 *x, size_t x_len, const rm_spectralcore_c32 *std_dev, size_t std_dev_len, int32_t direction, int32_t norm, rm_spectralcore_c32 *out, size_t out_len, rm_spectralcore_variance32 *variance, size_t variance_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_fft(const rm_spectralcore_c64 *x, size_t x_len, int32_t direction, int32_t norm, rm_spectralcore_c64 *out, size_t out_len, rm_spectralcore_c64 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_fft_f32(const rm_spectralcore_c32 *x, size_t x_len, int32_t direction, int32_t norm, rm_spectralcore_c32 *out, size_t out_len, rm_spectralcore_c32 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_fft_u(const rm_spectralcore_c64 *x, size_t x_len, const rm_spectralcore_c64 *std_dev, size_t std_dev_len, int32_t direction, int32_t norm, rm_spectralcore_c64 *out, size_t out_len, rm_spectralcore_variance64 *variance, size_t variance_len, rm_spectralcore_c64 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_fft_u_f32(const rm_spectralcore_c32 *x, size_t x_len, const rm_spectralcore_c32 *std_dev, size_t std_dev_len, int32_t direction, int32_t norm, rm_spectralcore_c32 *out, size_t out_len, rm_spectralcore_variance32 *variance, size_t variance_len, rm_spectralcore_c32 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_rfft(const double *x, size_t x_len, int32_t norm, rm_spectralcore_c64 *out, size_t out_len, rm_spectralcore_c64 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_rfft_f32(const float *x, size_t x_len, int32_t norm, rm_spectralcore_c32 *out, size_t out_len, rm_spectralcore_c32 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_rfft_u(const double *x, size_t x_len, const double *std_dev, size_t std_dev_len, int32_t norm, rm_spectralcore_c64 *out, size_t out_len, rm_spectralcore_variance64 *variance, size_t variance_len, rm_spectralcore_c64 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_rfft_u_f32(const float *x, size_t x_len, const float *std_dev, size_t std_dev_len, int32_t norm, rm_spectralcore_c32 *out, size_t out_len, rm_spectralcore_variance32 *variance, size_t variance_len, rm_spectralcore_c32 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_irfft(const rm_spectralcore_c64 *x, size_t x_len, int32_t norm, double *out, size_t out_len, rm_spectralcore_c64 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_irfft_f32(const rm_spectralcore_c32 *x, size_t x_len, int32_t norm, float *out, size_t out_len, rm_spectralcore_c32 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_irfft_u(const rm_spectralcore_c64 *x, size_t x_len, const rm_spectralcore_c64 *std_dev, size_t std_dev_len, int32_t norm, double *out, size_t out_len, double *out_std_dev, size_t out_std_dev_len, rm_spectralcore_c64 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_irfft_u_f32(const rm_spectralcore_c32 *x, size_t x_len, const rm_spectralcore_c32 *std_dev, size_t std_dev_len, int32_t norm, float *out, size_t out_len, float *out_std_dev, size_t out_std_dev_len, rm_spectralcore_c32 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_real_transform(const double *x, size_t x_len, int32_t kind, int32_t norm, double *out, size_t out_len, rm_spectralcore_c64 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_real_transform_f32(const float *x, size_t x_len, int32_t kind, int32_t norm, float *out, size_t out_len, rm_spectralcore_c32 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_inverse_real_transform(const double *x, size_t x_len, int32_t kind, int32_t norm, double *out, size_t out_len, rm_spectralcore_c64 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_inverse_real_transform_f32(const float *x, size_t x_len, int32_t kind, int32_t norm, float *out, size_t out_len, rm_spectralcore_c32 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_real_transform_u(const double *x, size_t x_len, const double *std_dev, size_t std_dev_len, int32_t kind, int32_t norm, double *out, size_t out_len, double *out_std_dev, size_t out_std_dev_len, rm_spectralcore_c64 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_real_transform_u_f32(const float *x, size_t x_len, const float *std_dev, size_t std_dev_len, int32_t kind, int32_t norm, float *out, size_t out_len, float *out_std_dev, size_t out_std_dev_len, rm_spectralcore_c32 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_fftn(const rm_spectralcore_c64 *x, size_t x_len, const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len, int32_t direction, int32_t norm, rm_spectralcore_c64 *out, size_t out_len, rm_spectralcore_c64 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_fftn_f32(const rm_spectralcore_c32 *x, size_t x_len, const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len, int32_t direction, int32_t norm, rm_spectralcore_c32 *out, size_t out_len, rm_spectralcore_c32 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_fftn_u(const rm_spectralcore_c64 *x, size_t x_len, const rm_spectralcore_c64 *std_dev, size_t std_dev_len, const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len, int32_t direction, int32_t norm, rm_spectralcore_c64 *out, size_t out_len, rm_spectralcore_variance64 *variance, size_t variance_len, rm_spectralcore_c64 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_fftn_u_f32(const rm_spectralcore_c32 *x, size_t x_len, const rm_spectralcore_c32 *std_dev, size_t std_dev_len, const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len, int32_t direction, int32_t norm, rm_spectralcore_c32 *out, size_t out_len, rm_spectralcore_variance32 *variance, size_t variance_len, rm_spectralcore_c32 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_rfftn(const double *x, size_t x_len, const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len, int32_t norm, rm_spectralcore_c64 *out, size_t out_len, rm_spectralcore_c64 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_rfftn_f32(const float *x, size_t x_len, const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len, int32_t norm, rm_spectralcore_c32 *out, size_t out_len, rm_spectralcore_c32 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_rfftn_u(const double *x, size_t x_len, const double *std_dev, size_t std_dev_len, const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len, int32_t norm, rm_spectralcore_c64 *out, size_t out_len, rm_spectralcore_variance64 *variance, size_t variance_len, rm_spectralcore_c64 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_rfftn_u_f32(const float *x, size_t x_len, const float *std_dev, size_t std_dev_len, const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len, int32_t norm, rm_spectralcore_c32 *out, size_t out_len, rm_spectralcore_variance32 *variance, size_t variance_len, rm_spectralcore_c32 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_irfftn(const rm_spectralcore_c64 *x, size_t x_len, const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len, int32_t norm, double *out, size_t out_len, rm_spectralcore_c64 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_irfftn_f32(const rm_spectralcore_c32 *x, size_t x_len, const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len, int32_t norm, float *out, size_t out_len, rm_spectralcore_c32 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_irfftn_u(const rm_spectralcore_c64 *x, size_t x_len, const rm_spectralcore_c64 *std_dev, size_t std_dev_len, const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len, int32_t norm, double *out, size_t out_len, double *out_std_dev, size_t out_std_dev_len, rm_spectralcore_c64 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_irfftn_u_f32(const rm_spectralcore_c32 *x, size_t x_len, const rm_spectralcore_c32 *std_dev, size_t std_dev_len, const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len, int32_t norm, float *out, size_t out_len, float *out_std_dev, size_t out_std_dev_len, rm_spectralcore_c32 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_hartley(const double *x, size_t x_len, int32_t norm, double *out, size_t out_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_hartley_f32(const float *x, size_t x_len, int32_t norm, float *out, size_t out_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_inverse_hartley(const double *x, size_t x_len, int32_t norm, double *out, size_t out_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_inverse_hartley_f32(const float *x, size_t x_len, int32_t norm, float *out, size_t out_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_hartley_u(const double *x, size_t x_len, const double *std_dev, size_t std_dev_len, int32_t norm, double *out, size_t out_len, double *out_std_dev, size_t out_std_dev_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_hartley_u_f32(const float *x, size_t x_len, const float *std_dev, size_t std_dev_len, int32_t norm, float *out, size_t out_len, float *out_std_dev, size_t out_std_dev_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_mdct(const double *x, size_t x_len, const double *window, size_t window_len, double *out, size_t out_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_mdct_f32(const float *x, size_t x_len, const float *window, size_t window_len, float *out, size_t out_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_imdct(const double *x, size_t x_len, const double *window, size_t window_len, double *out, size_t out_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_imdct_f32(const float *x, size_t x_len, const float *window, size_t window_len, float *out, size_t out_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_walsh_hadamard(const double *x, size_t x_len, int32_t order, int32_t norm, double *out, size_t out_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_walsh_hadamard_f32(const float *x, size_t x_len, int32_t order, int32_t norm, float *out, size_t out_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_inverse_walsh_hadamard(const double *x, size_t x_len, int32_t order, int32_t norm, double *out, size_t out_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_inverse_walsh_hadamard_f32(const float *x, size_t x_len, int32_t order, int32_t norm, float *out, size_t out_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_fftfreq(double spacing, double *out, size_t out_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_fftfreq_f32(float spacing, float *out, size_t out_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_rfftfreq(size_t n, double spacing, double *out, size_t out_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_rfftfreq_f32(size_t n, float spacing, float *out, size_t out_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_fftshift(rm_spectralcore_c64 *x, size_t x_len, const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_fftshift_f32(rm_spectralcore_c32 *x, size_t x_len, const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_ifftshift(rm_spectralcore_c64 *x, size_t x_len, const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_ifftshift_f32(rm_spectralcore_c32 *x, size_t x_len, const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_transform_axes(const rm_spectralcore_c64 *x, size_t x_len, const size_t *shape, size_t ndim, const int32_t *kinds, size_t kinds_len, int32_t norm, rm_spectralcore_c64 *out, size_t out_len, rm_spectralcore_c64 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_transform_axes_f32(const rm_spectralcore_c32 *x, size_t x_len, const size_t *shape, size_t ndim, const int32_t *kinds, size_t kinds_len, int32_t norm, rm_spectralcore_c32 *out, size_t out_len, rm_spectralcore_c32 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_transform_axes_u(const rm_spectralcore_c64 *x, size_t x_len, const rm_spectralcore_c64 *std_dev, size_t std_dev_len, const size_t *shape, size_t ndim, const int32_t *kinds, size_t kinds_len, int32_t norm, rm_spectralcore_c64 *out, size_t out_len, rm_spectralcore_variance64 *variance, size_t variance_len, rm_spectralcore_c64 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_transform_axes_u_f32(const rm_spectralcore_c32 *x, size_t x_len, const rm_spectralcore_c32 *std_dev, size_t std_dev_len, const size_t *shape, size_t ndim, const int32_t *kinds, size_t kinds_len, int32_t norm, rm_spectralcore_c32 *out, size_t out_len, rm_spectralcore_variance32 *variance, size_t variance_len, rm_spectralcore_c32 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_fft_batch(const rm_spectralcore_c64 *x, size_t x_len, const size_t *offsets, size_t offsets_len, int32_t direction, int32_t norm, rm_spectralcore_c64 *out, size_t out_len, rm_spectralcore_c64 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_fft_batch_f32(const rm_spectralcore_c32 *x, size_t x_len, const size_t *offsets, size_t offsets_len, int32_t direction, int32_t norm, rm_spectralcore_c32 *out, size_t out_len, rm_spectralcore_c32 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_fft_batch_u(const rm_spectralcore_c64 *x, size_t x_len, const rm_spectralcore_c64 *std_dev, size_t std_dev_len, const size_t *offsets, size_t offsets_len, int32_t direction, int32_t norm, rm_spectralcore_c64 *out, size_t out_len, rm_spectralcore_variance64 *variance, size_t variance_len, rm_spectralcore_c64 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_fft_batch_u_f32(const rm_spectralcore_c32 *x, size_t x_len, const rm_spectralcore_c32 *std_dev, size_t std_dev_len, const size_t *offsets, size_t offsets_len, int32_t direction, int32_t norm, rm_spectralcore_c32 *out, size_t out_len, rm_spectralcore_variance32 *variance, size_t variance_len, rm_spectralcore_c32 *scratch, size_t scratch_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_polar(rm_spectralcore_c64 value, rm_spectralcore_variance64 variance, rm_spectralcore_polar64 *out, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_polar_f32(rm_spectralcore_c32 value, rm_spectralcore_variance32 variance, rm_spectralcore_polar32 *out, rm_spectralcore_detail *detail);

size_t rm_spectralcore_fft_scratch_len(size_t n);

size_t rm_spectralcore_real_scratch_len(size_t n, int32_t kind);

size_t rm_spectralcore_fftn_scratch_len(const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len);

size_t rm_spectralcore_rfftn_scratch_len(const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len);

size_t rm_spectralcore_irfftn_scratch_len(const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len);

size_t rm_spectralcore_transform_axes_scratch_len(const size_t *shape, size_t ndim, const int32_t *kinds, size_t kinds_len);

size_t rm_spectralcore_fft_batch_scratch_len(const size_t *offsets, size_t offsets_len);

int32_t rm_spectralcore_next_fast_len(size_t n, size_t *out, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_rfft_ratio(const rm_ratio *x, size_t x_len, int32_t norm, rm_spectralcore_c64 *out, size_t out_len, rm_spectralcore_c64 *scratch, size_t scratch_len, double *work, size_t work_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_rfft_i64(const int64_t *x, size_t x_len, int32_t norm, rm_spectralcore_c64 *out, size_t out_len, rm_spectralcore_c64 *scratch, size_t scratch_len, double *work, size_t work_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_rfftn_ratio(const rm_ratio *x, size_t x_len, const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len, int32_t norm, rm_spectralcore_c64 *out, size_t out_len, rm_spectralcore_c64 *scratch, size_t scratch_len, double *work, size_t work_len, rm_spectralcore_detail *detail);

int32_t rm_spectralcore_rfftn_i64(const int64_t *x, size_t x_len, const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len, int32_t norm, rm_spectralcore_c64 *out, size_t out_len, rm_spectralcore_c64 *scratch, size_t scratch_len, double *work, size_t work_len, rm_spectralcore_detail *detail);
