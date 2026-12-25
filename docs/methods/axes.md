# Methods: src/axes.rs

Each section says what the function calculates and what the code does.

## fftn_scratch_len

Calculates the number of complex scratch items for `fftn` and `fftn_u`.

Equation: `scratch = max over axes a of (2 * n_a + fft_scratch_len(n_a))`, where `n_a` is the length of axis `a`. An axis that is not in `shape` counts as 0. The sums saturate at `usize::MAX`.

Valid range: any slices; the function makes no error. This is a definition: it states the buffers that `fftn` uses (two lines and the scratch of one line).

## fftn

Calculates the Fourier transform along each axis in `axes`, in place of a C-order array, one line at a time.

Equation: on each chosen axis of length `n`, `out[k] = c * sum_j x[j] * exp(-+2 pi i j k / n)`, where `c` comes from `norm` and `n`. The sign is minus for the forward direction.

Steps: the code checks shape, axes and lengths, then copies a line out through the scratch, calls the one-axis `fft` code on it and copies the result back. A line has distance `stride` between items. With no axes the result is a copy of `x`.

Range and errors: lengths from 1 to 2^32 - 1; finite input; a repeated or missing axis, and a short `scratch`, give an error. Source: the numpy documentation is named for the conventions and was not read (`read: none`). The function is in the gap list.

## fftfreq

Calculates the frequency of each bin of `fft`, in cycles for each unit of `spacing`.

Equation: `f[k] = k / (n * spacing)` for `k = 0 .. (n - 1) / 2`, and `f[k] = (k - n) / (n * spacing)` for the rest, with `n = out.len()` and integer division.

Steps: the code checks `n` (1 to 2^32 - 1) and `spacing` (not 0, finite), then writes the two runs. Errors name `out` or `spacing` and leave `out` unchanged. This is a definition of the bin order.

## rfftfreq

Calculates the frequency of each bin of `rfft`.

Equation: `f[k] = k / (n * spacing)` for `k = 0 .. n / 2`, so `out` has `n / 2 + 1` items.

Errors: `n` of 0 or above 2^32 - 1, `out` of another length, `spacing` 0 or not finite. This is a definition.

## fftshift

Moves the zero frequency to the middle of each chosen axis, in place.

Equation: on an axis of length `n` the items rotate by `n / 2` places to the higher index (integer division).

Steps: for each axis and each line, the code reverses the whole line, then the first `r` items, then the rest, with `r = n / 2`. That gives the rotation without extra memory. Errors: the shape and axes errors of `fftn`, and a wrong length of `x`. This is a definition.

## ifftshift

Undoes `fftshift`.

Equation: the same rotation with `r = n - n / 2`, which is the inverse of the rotation by `n / 2`. The steps and errors are those of `fftshift`. This is a definition.
