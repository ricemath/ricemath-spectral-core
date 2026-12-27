/* The example of docs/c-api.md: a forward transform with uncertainties, then amplitude and phase. */
#include <stdio.h>

#include "ricemath_spectral_core.h"

int main(void)
{
    const rm_spectralcore_c64 x[4] = {{1.0, 0.0}, {2.0, 0.0}, {3.0, 0.0}, {4.0, 0.0}};
    const rm_spectralcore_c64 std_dev[1] = {{0.5, 0.5}};
    rm_spectralcore_c64 out[4];
    rm_spectralcore_variance64 variance[4];
    rm_spectralcore_c64 scratch[32];
    rm_spectralcore_polar64 polar;
    rm_spectralcore_detail detail;
    int32_t status;
    size_t i;

    if (rm_spectralcore_fft_scratch_len(4) > 32) {
        return 2;
    }
    status = rm_spectralcore_fft_u(x, 4, std_dev, 1, RM_SPECTRALCORE_FORWARD,
                                   RM_SPECTRALCORE_NORM_BACKWARD, out, 4, variance, 4, scratch, 32,
                                   &detail);
    if (status != RM_SPECTRALCORE_OK) {
        (void)printf("error %d: %s: %s\n", (int)status, detail.argument, detail.reason);
        return 1;
    }
    for (i = 0; i < 4; i++) {
        (void)printf("y[%u] = %.3f%+.3fi, variance %.3f %.3f %.3f\n", (unsigned)i, out[i].re,
                     out[i].im, variance[i].re, variance[i].im, variance[i].covariance);
    }
    status = rm_spectralcore_polar(out[1], variance[1], &polar, &detail);
    if (status != RM_SPECTRALCORE_OK) {
        (void)printf("error %d: %s: %s\n", (int)status, detail.argument, detail.reason);
        return 1;
    }
    (void)printf("amplitude %.3f +- %.3f, phase %.3f +- %.3f\n", polar.amplitude,
                 polar.amplitude_std_dev, polar.phase, polar.phase_std_dev);
    status = rm_spectralcore_fft(NULL, 4, 0, 0, out, 4, scratch, 32, &detail);
    (void)printf("status %d: %s: %s\n", (int)status, detail.argument, detail.reason);
    {
        /* One value check and one error check for each real-transform family. */
        const double r[4] = {1, 2, 3, 4};
        const double window[4] = {1, 1, 1, 1};
        const size_t shape[1] = {4};
        const size_t axes[1] = {0};
        double real_out[4] = {0};
        double lap[2] = {0};
        rm_spectralcore_c64 spec[3];
        rm_spectralcore_c64 rscratch[32];
        if (rm_spectralcore_rfftn_scratch_len(shape, 1, axes, 1) > 32 ||
            rm_spectralcore_irfftn_scratch_len(shape, 1, axes, 1) > 32) {
            return 2;
        }
        if (rm_spectralcore_rfftn(r, 4, shape, 1, axes, 1, 0, spec, 3, rscratch, 32, &detail) !=
                RM_SPECTRALCORE_OK || spec[0].re != 10.0 ||
            rm_spectralcore_rfftn(r, 4, shape, 1, axes, 1, 0, spec, 2, rscratch, 32, &detail) ==
                RM_SPECTRALCORE_OK) {
            return 3;
        }
        if (rm_spectralcore_irfftn(spec, 3, shape, 1, axes, 1, 0, real_out, 4, rscratch, 32,
                                   &detail) != RM_SPECTRALCORE_OK ||
            real_out[2] < 2.999999 || real_out[2] > 3.000001 ||
            rm_spectralcore_irfftn(spec, 3, shape, 1, axes, 1, 0, real_out, 3, rscratch, 32,
                                   &detail) == RM_SPECTRALCORE_OK) {
            return 4;
        }
        if (rm_spectralcore_hartley(r, 4, 0, real_out, 4, &detail) != RM_SPECTRALCORE_OK ||
            real_out[0] != 10.0 ||
            rm_spectralcore_hartley(r, 4, 0, real_out, 3, &detail) == RM_SPECTRALCORE_OK) {
            return 5;
        }
        if (rm_spectralcore_mdct(r, 4, window, 4, lap, 2, &detail) != RM_SPECTRALCORE_OK ||
            rm_spectralcore_mdct(r, 4, window, 4, lap, 1, &detail) == RM_SPECTRALCORE_OK) {
            return 6;
        }
        if (rm_spectralcore_walsh_hadamard(r, 4, 0, 0, real_out, 4, &detail) !=
                RM_SPECTRALCORE_OK || real_out[0] != 10.0 ||
            rm_spectralcore_walsh_hadamard(r, 3, 0, 0, real_out, 3, &detail) ==
                RM_SPECTRALCORE_OK) {
            return 7;
        }
    }
    return 0;
}
