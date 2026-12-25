# Methods: src/mixed.rs

## transform_axes_scratch_len

Calculates the scratch length: `max over axes with a kind other than None of (4 n + work_len(n, kind))`, where `work_len` is the private scratch need of one line for that kind. With no such axis the result is 0. Sums saturate. This is a definition of the buffers used.

## transform_axes

Calculates a different transform on each axis of a C-order array.

Steps: a Fourier axis uses `fft` with `norm` and the length of the axis; a real axis uses `real_transform` on the real and on the imaginary part one by one; `None` leaves the axis as it is. The axes go one after the other, one line at a time. The kernel is the product of the kernels of the axes. Errors: shape, `kinds` length, DCT-I with fewer than two samples, non-finite values, short scratch. No work is named; the function is in the gap list.

## fft_batch_scratch_len

Calculates `max over rows of fft_scratch_len(row length)`, with 0 for an empty row and for fewer than two offsets. This is a definition.

## fft_batch

Row `i` is `x[offsets[i]..offsets[i + 1]]`. The code runs `fft` on each row alone, with the length of the row for `norm`. An empty row gives an empty row. Errors: offsets that do not start at 0, fall, or do not end at the length of `x`; non-finite values; short scratch. No work is named; the function is in the gap list.
