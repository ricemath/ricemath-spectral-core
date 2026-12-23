# RiceMath.SpectralCore for .NET

Fourier, cosine and sine transforms with exact output uncertainties.
The package holds the C library. You install no other library.

## Install

```
dotnet add package RiceMath.SpectralCore
```

## Platforms

The package holds the C library in `runtimes/<rid>/native/` for these platforms:

- linux-x64
- linux-arm64
- osx-x64
- osx-arm64
- win-x64
- win-arm64

`.github/workflows/c-release.yml` builds all six. No listed platform is missing.
Other platforms (for example linux-musl) are not built.
For one of them, build the C library and set `RICEMATH_SPECTRAL_CORE_LIB` to its path.

## Licence

MIT OR Apache-2.0. Project page: https://ricemath.com

## Functions with no method

The C library has scratch-size functions. They have no .NET method, because the binding
allocates its own memory. Each has its reason here:

- `fft_scratch_len`: the binding sizes its scratch memory itself.
- `real_scratch_len`: the binding sizes its scratch memory itself.
- `fftn_scratch_len`: the binding sizes its scratch memory itself.
- `transform_axes_scratch_len`: the binding sizes its scratch memory itself.
- `fft_batch_scratch_len`: the binding sizes its scratch memory itself.
- `rfftn`: no method in this language yet.
- `rfftn_f32`: no method in this language yet.
- `rfftn_u`: no method in this language yet.
- `rfftn_u_f32`: no method in this language yet.
- `irfftn`: no method in this language yet.
- `irfftn_f32`: no method in this language yet.
- `irfftn_u`: no method in this language yet.
- `irfftn_u_f32`: no method in this language yet.
- `hartley`: no method in this language yet.
- `hartley_f32`: no method in this language yet.
- `inverse_hartley`: no method in this language yet.
- `inverse_hartley_f32`: no method in this language yet.
- `hartley_u`: no method in this language yet.
- `hartley_u_f32`: no method in this language yet.
- `mdct`: no method in this language yet.
- `mdct_f32`: no method in this language yet.
- `imdct`: no method in this language yet.
- `imdct_f32`: no method in this language yet.
- `walsh_hadamard`: no method in this language yet.
- `walsh_hadamard_f32`: no method in this language yet.
- `inverse_walsh_hadamard`: no method in this language yet.
- `inverse_walsh_hadamard_f32`: no method in this language yet.
- `rfftn_scratch_len`: no method in this language yet.
- `irfftn_scratch_len`: no method in this language yet.
