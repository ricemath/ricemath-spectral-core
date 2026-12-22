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
    return 0;
}
