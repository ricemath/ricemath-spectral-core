/* Calls each export of the C library at least once, for double and for float. */
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

#include "ricemath_spectral_core.h"

#define N 4U
#define SCRATCH 128U

static int failures = 0;

#define CHECK(cond)                                                          \
    do {                                                                     \
        if (!(cond)) {                                                       \
            (void)fprintf(stderr, "smoke.c:%d: check failed: %s\n", __LINE__, #cond); \
            failures++;                                                      \
        }                                                                    \
    } while (0)

static int near_(double a, double b)
{
    return a - b < 1e-3 && b - a < 1e-3;
}

#define NEAR(a, b) near_((double)(a), (double)(b))

/* One smoke function for each float type: SFX is the export suffix, empty for double. */
#define DEFINE_SMOKE(NAME, SFX, T, C, V, P)                                        \
    static void NAME(void)                                                         \
    {                                                                              \
        const C x[N] = {{1, 0}, {2, 0}, {3, 0}, {4, 0}};                           \
        const C sd[1] = {{(T)0.5, (T)0.25}};                                       \
        const T xr[N] = {1, 2, 3, 4};                                              \
        const T sr[1] = {(T)0.5};                                                  \
        const size_t shape[2] = {2, 2};                                            \
        const size_t axes[2] = {0, 1};                                             \
        const int32_t kinds[2] = {RM_SPECTRALCORE_AXIS_FORWARD,                    \
                                  RM_SPECTRALCORE_AXIS_REAL + RM_SPECTRALCORE_DCT2}; \
        const size_t offsets[3] = {0, 1, 4};                                       \
        C out[N] = {{0, 0}};                                                       \
        C scratch[SCRATCH] = {{0, 0}};                                             \
        C shifted[N];                                                              \
        V var[N];                                                                  \
        T real[N];                                                                 \
        T real_sd[N];                                                              \
        T freq[N];                                                                 \
        P polar;                                                                   \
        rm_spectralcore_detail detail;                                             \
        size_t fast = 0;                                                           \
        size_t i;                                                                  \
        CHECK(rm_spectralcore_fft_scratch_len(N) <= SCRATCH);                      \
        CHECK(rm_spectralcore_real_scratch_len(N, RM_SPECTRALCORE_DCT2) <= SCRATCH); \
        CHECK(rm_spectralcore_fftn_scratch_len(shape, 2, axes, 2) <= SCRATCH);     \
        CHECK(rm_spectralcore_transform_axes_scratch_len(shape, 2, kinds, 2) <= SCRATCH); \
        CHECK(rm_spectralcore_fft_batch_scratch_len(offsets, 3) <= SCRATCH);       \
        CHECK(rm_spectralcore_dft_direct##SFX(x, N, 0, 0, out, N, &detail) == 0);  \
        CHECK(NEAR(out[0].re, (T)10) && NEAR(out[1].re, (T)-2) && NEAR(out[1].im, (T)2)); \
        CHECK(rm_spectralcore_dft_direct_u##SFX(x, N, sd, 1, 0, 0, out, N, var, N, &detail) == 0); \
        CHECK(NEAR(var[0].re, (T)1) && NEAR(var[0].im, (T)0.25));                  \
        CHECK(rm_spectralcore_fft##SFX(x, N, 0, 0, out, N, scratch, SCRATCH, &detail) == 0); \
        CHECK(NEAR(out[3].re, (T)-2) && NEAR(out[3].im, (T)-2));                   \
        CHECK(rm_spectralcore_fft_u##SFX(x, N, sd, 1, 0, 0, out, N, var, N, scratch, SCRATCH, &detail) == 0); \
        CHECK(NEAR(var[2].re, (T)1));                                              \
        CHECK(rm_spectralcore_rfft##SFX(xr, N, 0, out, 3, scratch, SCRATCH, &detail) == 0); \
        CHECK(NEAR(out[2].re, (T)-2));                                             \
        CHECK(rm_spectralcore_rfft_u##SFX(xr, N, sr, 1, 0, out, 3, var, 3, scratch, SCRATCH, &detail) == 0); \
        CHECK(rm_spectralcore_irfft##SFX(out, 3, 0, real, N, scratch, SCRATCH, &detail) == 0); \
        CHECK(rm_spectralcore_rfft##SFX(xr, N, 0, out, 3, scratch, SCRATCH, &detail) == 0); \
        CHECK(rm_spectralcore_irfft##SFX(out, 3, 0, real, N, scratch, SCRATCH, &detail) == 0); \
        for (i = 0; i < N; i++) { CHECK(NEAR(real[i], xr[i])); }                   \
        CHECK(rm_spectralcore_irfft_u##SFX(out, 3, sd, 1, 0, real, N, real_sd, N, scratch, SCRATCH, &detail) == 0); \
        CHECK(rm_spectralcore_real_transform##SFX(xr, N, RM_SPECTRALCORE_DCT2, 1, real, N, scratch, SCRATCH, &detail) == 0); \
        CHECK(rm_spectralcore_inverse_real_transform##SFX(real, N, RM_SPECTRALCORE_DCT2, 1, real_sd, N, scratch, SCRATCH, &detail) == 0); \
        for (i = 0; i < N; i++) { CHECK(NEAR(real_sd[i], xr[i])); }                \
        CHECK(rm_spectralcore_real_transform_u##SFX(xr, N, sr, 1, RM_SPECTRALCORE_DST1, 0, real, N, real_sd, N, scratch, SCRATCH, &detail) == 0); \
        CHECK(rm_spectralcore_fftn##SFX(x, N, shape, 2, axes, 2, 0, 0, out, N, scratch, SCRATCH, &detail) == 0); \
        CHECK(NEAR(out[0].re, (T)10));                                             \
        CHECK(rm_spectralcore_fftn_u##SFX(x, N, sd, 1, shape, 2, axes, 2, 0, 0, out, N, var, N, scratch, SCRATCH, &detail) == 0); \
        CHECK(rm_spectralcore_fftfreq##SFX((T)1, freq, N, &detail) == 0);          \
        CHECK(NEAR(freq[1], (T)0.25) && NEAR(freq[3], (T)-0.25));                  \
        CHECK(rm_spectralcore_rfftfreq##SFX(N, (T)1, freq, 3, &detail) == 0);      \
        CHECK(NEAR(freq[2], (T)0.5));                                              \
        for (i = 0; i < N; i++) { shifted[i] = x[i]; }                             \
        CHECK(rm_spectralcore_fftshift##SFX(shifted, N, shape, 2, axes, 2, &detail) == 0); \
        CHECK(rm_spectralcore_ifftshift##SFX(shifted, N, shape, 2, axes, 2, &detail) == 0); \
        for (i = 0; i < N; i++) { CHECK(NEAR(shifted[i].re, x[i].re)); }           \
        CHECK(rm_spectralcore_transform_axes##SFX(x, N, shape, 2, kinds, 2, 0, out, N, scratch, SCRATCH, &detail) == 0); \
        CHECK(rm_spectralcore_transform_axes_u##SFX(x, N, sd, 1, shape, 2, kinds, 2, 0, out, N, var, N, scratch, SCRATCH, &detail) == 0); \
        CHECK(rm_spectralcore_fft_batch##SFX(x, N, offsets, 3, 0, 0, out, N, scratch, SCRATCH, &detail) == 0); \
        CHECK(rm_spectralcore_fft_batch_u##SFX(x, N, sd, 1, offsets, 3, 0, 0, out, N, var, N, scratch, SCRATCH, &detail) == 0); \
        {                                                                          \
            const C value = {3, 4};                                                \
            const V variance = {(T)0.01, (T)0.01, 0};                              \
            CHECK(rm_spectralcore_polar##SFX(value, variance, &polar, &detail) == 0); \
            CHECK(NEAR(polar.amplitude, (T)5) && NEAR(polar.amplitude_std_dev, (T)0.1)); \
        }                                                                          \
        CHECK(rm_spectralcore_fft##SFX(NULL, N, 0, 0, out, N, scratch, SCRATCH, &detail) == RM_SPECTRALCORE_NULL_POINTER); \
        CHECK(detail.kind == RM_SPECTRALCORE_NULL_POINTER);                        \
        CHECK(rm_spectralcore_next_fast_len(7, &fast, &detail) == 0 && fast == 8); \
    }

DEFINE_SMOKE(smoke_double, , double, rm_spectralcore_c64, rm_spectralcore_variance64, rm_spectralcore_polar64)
DEFINE_SMOKE(smoke_float, _f32, float, rm_spectralcore_c32, rm_spectralcore_variance32, rm_spectralcore_polar32)

int main(void)
{
    smoke_double();
    smoke_float();
    (void)printf("smoke %s\n", failures == 0 ? "ok" : "failed");
    return failures == 0 ? 0 : 1;
}
