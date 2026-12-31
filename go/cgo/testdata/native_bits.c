/* Native C replay of the fresh DFT inputs for the cgo bit comparison. */
#include "ricemath_spectral_core.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(int argc, char **argv) {
    if (argc < 6 || (argc - 4) % 2 != 0) return 1;
    const size_t n = (size_t)(argc - 4) / 2;
    if (n > 128) return 1;
    rm_spectralcore_c64 x64[128], y64[128];
    rm_spectralcore_c32 x32[128], y32[128];
    for (size_t j = 0; j < n; ++j) {
        x64[j].re = strtod(argv[4 + 2*j], NULL);
        x64[j].im = strtod(argv[5 + 2*j], NULL);
        x32[j].re = (float)x64[j].re;
        x32[j].im = (float)x64[j].im;
    }
    rm_spectralcore_detail detail;
    const int direction = atoi(argv[2]), norm = atoi(argv[3]);
    if (strcmp(argv[1], "64") == 0) {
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
