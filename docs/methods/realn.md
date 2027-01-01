# Methods: src/realn.rs

## rfftn_scratch_len

The same value as `fftn_scratch_len` for the same shape and axes. This is a definition.

## irfftn_scratch_len

Calculates `copy + fftn_scratch_len(shape, axes)`, where `copy` is the number of items of the half spectrum: the product of the shape with the last chosen axis changed to `n / 2 + 1`. it is 0 when there is no axis or the last axis is outsid <<cut 49 chars by kit>>

## rfftn

Calculates the transform of real data along `axes`, as numpy `rfftn`: the last of `axes` is the real axis, whose length `n` becomes `n / 2 + 1`. The values are those of `fftn` on the same data as complex numbers, on the bins kept. Source: t <<cut 54 chars by kit>>

## irfftn

The inverse: `shape` is the shape of the real result. the half spectrum has length `n / 2 + 1` on the real axis. The imaginary part of bins 0 and `n / 2` (even n) is not used. Source: the numpy documentation, `read: none`. In the gap list.

KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 55 bytes)
