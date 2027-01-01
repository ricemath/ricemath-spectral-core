/* Native C replay of the fresh DFT inputs for the cgo bit comparison. */
#include "ricemath_spectral_core.h"
#include <inttypes.h>
#include <stdio.h>
#include <string.h>

int main(void) {
    int width, direction, norm;
    size_t n;
    if (scanf("%d %d %d %zu", &width, &direction, &norm, &n) != 4) return 1;
    if ((width != 32 && width != 64) || n == 0 || n > 128) return 1;
    rm_spectralcore_c64 x64[128], y64[128];
    rm_spectralcore_c32 x32[128], y32[128];
    for (size_t j = 0; j < n; ++j) {
        if (scanf("%lf %lf", &x64[j].re, &x64[j].im) != 2) return 1;
        x32[j].re = (float)x64[j].re;
        x32[j].im = (float)x64[j].im;
    }
    rm_spectralcore_detail detail;
    if (width == 64) {
        if (rm_spectralcore_dft_direct(x64, n, direction, norm, y64, n, &detail) != 0) return 1;
        for (size_t j = 0; j < n; ++j) {
            uint64_t re, im;
            memcpy(&re, &y64[j].re, sizeof re);
            memcpy(&im, &y64[j].im, sizeof im);
            printf("%016" PRIx64 " %016" PRIx64 "\n", re, im);
        }
    } else {
        if (rm_spectralcore_dft_direct_f32(x32, n, direction, norm, y32, n, &detail) != 0) return 1;
        for (size_t j = 0; j < n; ++j) {
            uint32_t re, im;
            memcpy(&re, &y32[j].re, sizeof re);
            memcpy(&im, &y32[j].im, sizeof im);
            printf("%08" PRIx32 " %08" PRIx32 "\n", re, im);
        }
    }
    return 0;
}
