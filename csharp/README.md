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
