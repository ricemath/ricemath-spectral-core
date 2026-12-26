/* Calls each export of the C library at least once, for double and for float. */
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "ricemath_spectral_core.h"

#define N 4U
#define SCRATCH 128U

static int failures = 0;

static void check(int ok, int line)
{
    if (!ok) {
        (void)fprintf(stderr, "smoke.c:%d: check failed\n", line);
        failures++;
    }
}

static int near_(double a, double b)
{
    return a - b < 1e-3 && b - a < 1e-3;
}

#define CHECK(cond) check((cond) != 0, __LINE__)
#define NEAR(a, b) near_((double)(a), (double)(b))
#define OK(call) CHECK((call) == RM_SPECTRALCORE_OK)

/* The Fourier exports. SFX is the export suffix: empty for double. */
#define DEFINE_FOURIER(TAG, SFX, T, C, V)                                                  \
    static void fourier_##TAG(void)                                                        \
    {                                                                                      \
        const C x[N] = {{1, 0}, {2, 0}, {3, 0}, {4, 0}};                                   \
        const C sd[1] = {{(T)0.5, (T)0.25}};                                               \
        const T xr[N] = {1, 2, 3, 4};                                                      \
        const T sr[1] = {(T)0.5};                                                          \
        C out[N] = {{0, 0}};                                                               \
        C scratch[SCRATCH] = {{0, 0}};                                                     \
        V var[N];                                                                          \
        T real[N];                                                                         \
        T real_sd[N];                                                                      \
        rm_spectralcore_detail detail;                                                     \
        CHECK(rm_spectralcore_fft_scratch_len(N) <= SCRATCH);                              \
        OK(rm_spectralcore_dft_direct##SFX(x, N, 0, 0, out, N, &detail));                  \
        CHECK(NEAR(out[0].re, 10));                                                        \
        CHECK(NEAR(out[1].im, 2));                                                         \
        OK(rm_spectralcore_dft_direct_u##SFX(x, N, sd, 1, 0, 0, out, N, var, N, &detail)); \
        CHECK(NEAR(var[0].re, 1));                                                         \
        CHECK(NEAR(var[0].im, 0.25));                                                      \
        OK(rm_spectralcore_fft##SFX(x, N, 0, 0, out, N, scratch, SCRATCH, &detail));       \
        CHECK(NEAR(out[3].re, -2));                                                        \
        CHECK(NEAR(out[3].im, -2));                                                        \
        OK(rm_spectralcore_fft_u##SFX(x, N, sd, 1, 0, 0, out, N, var, N, scratch, SCRATCH, &detail)); \
        CHECK(NEAR(var[2].re, 1));                                                         \
        OK(rm_spectralcore_rfft##SFX(xr, N, 0, out, 3, scratch, SCRATCH, &detail));        \
        CHECK(NEAR(out[2].re, -2));                                                        \
        OK(rm_spectralcore_rfft_u##SFX(xr, N, sr, 1, 0, out, 3, var, 3, scratch, SCRATCH, &detail)); \
        OK(rm_spectralcore_rfft##SFX(xr, N, 0, out, 3, scratch, SCRATCH, &detail));        \
        OK(rm_spectralcore_irfft##SFX(out, 3, 0, real, N, scratch, SCRATCH, &detail));     \
        CHECK(NEAR(real[3], 4));                                                           \
        OK(rm_spectralcore_irfft_u##SFX(out, 3, sd, 1, 0, real, N, real_sd, N, scratch, SCRATCH, &detail)); \
    }

/* The real transforms and the frequency lists. */
#define DEFINE_REAL(TAG, SFX, T)                                                           \
    static void real_##TAG(void)                                                           \
    {                                                                                      \
        const T xr[N] = {1, 2, 3, 4};                                                      \
        const T sr[1] = {(T)0.5};                                                          \
        rm_spectralcore_c64 scratch[SCRATCH] = {{0, 0}};                                   \
        rm_spectralcore_c32 scratch32[SCRATCH] = {{0, 0}};                                 \
        T real[N];                                                                         \
        T back[N];                                                                         \
        T real_sd[N];                                                                      \
        T freq[N];                                                                         \
        rm_spectralcore_detail detail;                                                     \
        CHECK(rm_spectralcore_real_scratch_len(N, RM_SPECTRALCORE_DCT2) <= SCRATCH);       \
        OK(rm_spectralcore_real_transform##SFX(xr, N, RM_SPECTRALCORE_DCT2, 1, real, N, SCR, SCRATCH, &detail)); \
        OK(rm_spectralcore_inverse_real_transform##SFX(real, N, RM_SPECTRALCORE_DCT2, 1, back, N, SCR, SCRATCH, &detail)); \
        CHECK(NEAR(back[2], 3));                                                           \
        OK(rm_spectralcore_real_transform_u##SFX(xr, N, sr, 1, RM_SPECTRALCORE_DST1, 0, real, N, real_sd, N, SCR, SCRATCH, &detail)); \
        OK(rm_spectralcore_fftfreq##SFX(1, freq, N, &detail));                             \
        CHECK(NEAR(freq[1], 0.25));                                                        \
        CHECK(NEAR(freq[3], -0.25));                                                       \
        OK(rm_spectralcore_rfftfreq##SFX(N, 1, freq, 3, &detail));                         \
        CHECK(NEAR(freq[2], 0.5));                                                         \
        (void)scratch;                                                                     \
        (void)scratch32;                                                                   \
    }

/* The N-d, mixed-axis and batch exports, and the shifts. */
#define DEFINE_AXES(TAG, SFX, T, C, V)                                                     \
    static void axes_##TAG(void)                                                           \
    {                                                                                      \
        const C x[N] = {{1, 0}, {2, 0}, {3, 0}, {4, 0}};                                   \
        const C sd[1] = {{(T)0.5, (T)0.25}};                                               \
        const size_t shape[2] = {2, 2};                                                    \
        const size_t axes[2] = {0, 1};                                                     \
        const int32_t kinds[2] = {RM_SPECTRALCORE_AXIS_FORWARD,                            \
                                  RM_SPECTRALCORE_AXIS_REAL + RM_SPECTRALCORE_DCT2};       \
        const size_t offsets[3] = {0, 1, 4};                                               \
        C out[N] = {{0, 0}};                                                               \
        C scratch[SCRATCH] = {{0, 0}};                                                     \
        C shifted[N];                                                                      \
        V var[N];                                                                          \
        rm_spectralcore_detail detail;                                                     \
        CHECK(rm_spectralcore_fftn_scratch_len(shape, 2, axes, 2) <= SCRATCH);             \
        CHECK(rm_spectralcore_transform_axes_scratch_len(shape, 2, kinds, 2) <= SCRATCH);  \
        CHECK(rm_spectralcore_fft_batch_scratch_len(offsets, 3) <= SCRATCH);               \
        OK(rm_spectralcore_fftn##SFX(x, N, shape, 2, axes, 2, 0, 0, out, N, scratch, SCRATCH, &detail)); \
        CHECK(NEAR(out[0].re, 10));                                                        \
        OK(rm_spectralcore_fftn_u##SFX(x, N, sd, 1, shape, 2, axes, 2, 0, 0, out, N, var, N, scratch, SCRATCH, &detail)); \
        memcpy(shifted, x, sizeof shifted);                                                \
        OK(rm_spectralcore_fftshift##SFX(shifted, N, shape, 2, axes, 2, &detail));         \
        CHECK(NEAR(shifted[0].re, 4));                                                     \
        OK(rm_spectralcore_ifftshift##SFX(shifted, N, shape, 2, axes, 2, &detail));        \
        CHECK(NEAR(shifted[0].re, 1));                                                     \
        OK(rm_spectralcore_transform_axes##SFX(x, N, shape, 2, kinds, 2, 0, out, N, scratch, SCRATCH, &detail)); \
        OK(rm_spectralcore_transform_axes_u##SFX(x, N, sd, 1, shape, 2, kinds, 2, 0, out, N, var, N, scratch, SCRATCH, &detail)); \
        OK(rm_spectralcore_fft_batch##SFX(x, N, offsets, 3, 0, 0, out, N, scratch, SCRATCH, &detail)); \
        OK(rm_spectralcore_fft_batch_u##SFX(x, N, sd, 1, offsets, 3, 0, 0, out, N, var, N, scratch, SCRATCH, &detail)); \
    }

/* The polar helper and the errors. */
#define DEFINE_MISC(TAG, SFX, T, C, V, P)                                                  \
    static void misc_##TAG(void)                                                           \
    {                                                                                      \
        const C x[N] = {{3, 4}};                                                           \
        const C value = {3, 4};                                                            \
        const V variance = {(T)0.01, (T)0.01, 0};                                          \
        const C zero = {(T)0.01, 0};                                                       \
        C out[N] = {{0, 0}};                                                               \
        C scratch[SCRATCH] = {{0, 0}};                                                     \
        P polar;                                                                           \
        rm_spectralcore_detail detail;                                                     \
        OK(rm_spectralcore_polar##SFX(value, variance, &polar, &detail));                  \
        CHECK(NEAR(polar.amplitude, 5));                                                   \
        CHECK(NEAR(polar.amplitude_std_dev, 0.1));                                         \
        CHECK(rm_spectralcore_polar##SFX(zero, variance, &polar, &detail) == RM_SPECTRALCORE_INVALID_INPUT); \
        CHECK(strcmp(detail.argument, "value") == 0);                                      \
        CHECK(rm_spectralcore_fft##SFX(NULL, N, 0, 0, out, N, scratch, SCRATCH, &detail) == RM_SPECTRALCORE_NULL_POINTER); \
        CHECK(detail.kind == RM_SPECTRALCORE_NULL_POINTER);                                \
        CHECK(strcmp(detail.argument, "x") == 0);                                          \
        CHECK(rm_spectralcore_fft##SFX(x, N, 7, 0, out, N, scratch, SCRATCH, &detail) == RM_SPECTRALCORE_INVALID_INPUT); \
    }

#define SCR scratch
DEFINE_FOURIER(double, , double, rm_spectralcore_c64, rm_spectralcore_variance64)
DEFINE_FOURIER(float, _f32, float, rm_spectralcore_c32, rm_spectralcore_variance32)

DEFINE_REAL(double, , double)
#undef SCR
#define SCR scratch32
DEFINE_REAL(float, _f32, float)
#undef SCR

DEFINE_AXES(double, , double, rm_spectralcore_c64, rm_spectralcore_variance64)
DEFINE_AXES(float, _f32, float, rm_spectralcore_c32, rm_spectralcore_variance32)
DEFINE_MISC(double, , double, rm_spectralcore_c64, rm_spectralcore_variance64,
            rm_spectralcore_polar64)
DEFINE_MISC(float, _f32, float, rm_spectralcore_c32, rm_spectralcore_variance32,
            rm_spectralcore_polar32)

/* The n-dimensional real, Hartley, MDCT and Walsh-Hadamard exports: one value check and one error check each. */
#define DEFINE_TRIG(TAG, SFX, T, C)                                                        \
    static void trig_##TAG(void)                                                           \
    {                                                                                      \
        const T x[4] = {1, 2, 3, 4};                                                       \
        const size_t shape[1] = {4};                                                       \
        const size_t axes[1] = {0};                                                        \
        const T window[4] = {1, 1, 1, 1};                                                  \
        T real_out[4] = {0};                                                               \
        T lap[2] = {0};                                                                    \
        C spec[3] = {{0, 0}};                                                              \
        C scratch[SCRATCH] = {{0, 0}};                                                     \
        rm_spectralcore_detail detail;                                                     \
        OK(rm_spectralcore_rfftn##SFX(x, 4, shape, 1, axes, 1, 0, spec, 3, scratch, SCRATCH,   \
                                      &detail));                                           \
        CHECK(NEAR(spec[0].re, 10));                                                       \
        CHECK(rm_spectralcore_rfftn##SFX(x, 4, shape, 1, axes, 1, 0, spec, 2, scratch,         \
                                         SCRATCH, &detail) == RM_SPECTRALCORE_LENGTH);     \
        OK(rm_spectralcore_irfftn##SFX(spec, 3, shape, 1, axes, 1, 0, real_out, 4, scratch,    \
                                       SCRATCH, &detail));                                 \
        CHECK(NEAR(real_out[2], 3));                                                       \
        CHECK(rm_spectralcore_irfftn##SFX(spec, 3, shape, 1, axes, 1, 0, real_out, 3, scratch, \
                                          SCRATCH, &detail) == RM_SPECTRALCORE_LENGTH);    \
        OK(rm_spectralcore_hartley##SFX(x, 4, 0, real_out, 4, &detail));                   \
        CHECK(NEAR(real_out[0], 10));                                                      \
        CHECK(rm_spectralcore_hartley##SFX(x, 4, 0, real_out, 3, &detail) ==               \
              RM_SPECTRALCORE_LENGTH);                                                     \
        OK(rm_spectralcore_mdct##SFX(x, 4, window, 4, lap, 2, &detail));                   \
        CHECK(rm_spectralcore_mdct##SFX(x, 4, window, 4, lap, 1, &detail) !=               \
              RM_SPECTRALCORE_OK);                                                         \
        OK(rm_spectralcore_walsh_hadamard##SFX(x, 4, 0, 0, real_out, 4, &detail));         \
        CHECK(NEAR(real_out[0], 10));                                                      \
        CHECK(rm_spectralcore_walsh_hadamard##SFX(x, 3, 0, 0, real_out, 3, &detail) ==     \
              RM_SPECTRALCORE_INVALID_INPUT);                                              \
    }

DEFINE_TRIG(double, , double, rm_spectralcore_c64)
DEFINE_TRIG(float, _f32, float, rm_spectralcore_c32)

int main(void)
{
    size_t next = 0;
    rm_spectralcore_detail detail;

    fourier_double();
    fourier_float();
    real_double();
    real_float();
    axes_double();
    axes_float();
    misc_double();
    misc_float();
    trig_double();
    trig_float();
    OK(rm_spectralcore_next_fast_len(N, &next, &detail));
    CHECK(next == N);
    return failures != 0;
}
