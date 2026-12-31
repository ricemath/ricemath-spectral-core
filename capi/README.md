# C library

See [the C API page](../docs/c-api.md) for the complete API.

## Number types

The plain form takes `double`. Add `_f32` for `float` inputs and outputs.
These forms use the same native arithmetic as before.
A value above the range of `float` cannot be a finite `float` input.
The input check rejects an infinity with status 1.

Add `_ratio` for exact input fractions. Each input is an `rm_ratio` with
`int64_t num` and `int64_t den`. A zero denominator gives status 1.
Add `_i64` for integer inputs. An `int32_t` fits in this form with no loss.
These names are necessary because C can change an `int64_t` to `double`
without a message, including integers above 2^53.
The forms reject an integer that `double` cannot hold exactly.
For example, 9007199254740993 gives status 1. This also applies to a fraction
that reduces to that integer. Other fractions are rounded once to `double`.

The shared list is `docs/number-forms.tsv`. It enables these input forms for
`rfft` and `rfftn`. Both have rounded complex outputs, as the Fourier kernel
uses sine and cosine. They return `rm_spectralcore_c64` values, not exact
fractions. No enabled function in the list has an exact fraction result.
The caller supplies a separate `double *work` and `size_t work_len` before
`detail`. It needs at least `x_len` items. A short buffer gives status 2.
All buffers follow the same pointer and overlap rules as the plain form.
The library does not allocate. An error leaves `out` unchanged; it can change
`work` and `scratch`.

This program shows each input form. The first output bin is 10 in each case.

```c
#include <stdio.h>
#include "ricemath_spectral_core.h"

int main(void)
{
    const double x[] = {1, 2, 3, 4};
    const float single[] = {1, 2, 3, 4};
    const int64_t integers[] = {1, 2, 3, 4};
    const rm_ratio ratios[] = {{1, 1}, {2, 1}, {3, 1}, {4, 1}};
    rm_spectralcore_c64 out[3], scratch[64];
    rm_spectralcore_c32 out32[3], scratch32[64];
    double work[4];
    if (rm_spectralcore_rfft(x, 4, 0, out, 3, scratch, 64, NULL) != 0) return 1;
    printf("double: %g\n", out[0].re);
    if (rm_spectralcore_rfft_f32(single, 4, 0, out32, 3, scratch32, 64, NULL) != 0) return 1;
    printf("float: %g\n", (double)out32[0].re);
    if (rm_spectralcore_rfft_ratio(ratios, 4, 0, out, 3, scratch, 64, work, 4, NULL) != 0) return 1;
    printf("ratio: %g\n", out[0].re);
    if (rm_spectralcore_rfft_i64(integers, 4, 0, out, 3, scratch, 64, work, 4, NULL) != 0) return 1;
    printf("integer: %g\n", out[0].re);
    return 0;
}
```

Output:

```text
double: 10
float: 10
ratio: 10
integer: 10
```

The list marks the other ratio and integer forms with `-`. They have no new
C forms. This includes `fftfreq`, `rfftfreq`, `real_transform`,
`inverse_real_transform`, `hartley`, `inverse_hartley`, `mdct`, `imdct`,
`walsh_hadamard`, and `inverse_walsh_hadamard`: the shared list does not yet
provide these forms. The complex or structured input of `dft_direct`, `fft`,
`irfft`, `fftn`, `irfftn`, `transform_axes`, `fft_batch`, and `polar` has no
ratio conversion in the list. A structure is not cast to an integer buffer.
The buffer sizes and shifts take no real input, so they need no new forms.
The existing `_f32` and `_u` names stay available.

