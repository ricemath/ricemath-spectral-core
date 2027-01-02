# Perl binding of the spectral core

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-core/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-core/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-core/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-core/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-core/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-core/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-core/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-core/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-core/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-core/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-core/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-core/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-core/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-spectral-core/blob/main/blood/README.md)


The spectral core finds the frequencies in a list of samples and gives the error of each result.
The Perl module `Math::RiceMath::SpectralCore` lets a Perl program call it.
It uses the C library through FFI::Platypus.
Each function takes plain Perl arrays and gives plain Perl arrays.
A complex number is `[re, im]`. A variance is `[re, im, covariance]`.

## Install

```sh
cpanm Math::RiceMath::SpectralCore
```

If the registry does not have this version, build it from the source:

1. Build the C library: `cargo build --release -p ricemath-spectral-core-capi`.
2. Install FFI::Platypus 2.00 or later and Test2::V0.
3. Use `perl -Iperl/lib your_script.pl`. To use another library file, set `RICEMATH_SPECTRAL_CORE_LIB` to its path.

## Quick start

Copy this script. It shows a good call and an error.

```perl
package main;

use strict;
use warnings;

use FindBin ();
use lib "$FindBin::Bin/../lib";
use Math::RiceMath::SpectralCore qw(fft rfft rfftfreq next_fast_len polar);

my $y = fft( [ [ 1, 0 ], [ 2, 0 ], [ 3, 0 ], [ 4, 0 ] ], 0, 0 );
print 'fft: ', join( q{ }, map {"($_->[0], $_->[1])"} @{$y} ), "\n";

my $h = rfft( [ 1, 0, -1, 0 ], 0 );
print 'rfft: ', join( q{ }, map {"($_->[0], $_->[1])"} @{$h} ), "\n";

print 'rfftfreq: ',      join( q{ }, @{ rfftfreq( 8, 0.5 ) } ), "\n";
print 'next_fast_len: ', next_fast_len(13),                     "\n";

my $p = polar( [ 3, 4 ], [ 0.01, 0.01, 0 ] );
printf "polar: amplitude %.1f phase %.4f\n", $p->{amplitude}, $p->{phase};

my $ok = eval { fft( [ [ 1, 0 ], [ 2, 0 ] ], 5, 0 ); 1 };
if ( !$ok && ref $@ && $@->isa('Math::RiceMath::SpectralCore::Error') ) {
    print 'error: ', ref $@, ' status ', $@->status, "\n";
}

1;
```

The output is in the section [Example](#example).

## Functions

Each name has a twin with the suffix `_f32`. The twin uses `float` in the C library.
The twin takes the same arguments.

| Name | Twin | Call |
| --- | --- | --- |
| [`polar`](#polar) | `polar_f32` | `polar($value, $variance)` |
| [`dft_direct`](#dft_direct) | `dft_direct_f32` | `dft_direct($x, $direction, $norm)` |
| [`dft_direct_u`](#dft_direct_u) | `dft_direct_u_f32` | `dft_direct_u($x, $std_dev, $direction, $norm)` |
| [`fft`](#fft) | `fft_f32` | `fft($x, $direction, $norm)` |
| [`fft_u`](#fft_u) | `fft_u_f32` | `fft_u($x, $std_dev, $direction, $norm)` |
| [`rfft`](#rfft) | `rfft_f32` | `rfft($x, $norm)` |
| [`rfft_u`](#rfft_u) | `rfft_u_f32` | `rfft_u($x, $std_dev, $norm)` |
| [`irfft`](#irfft) | `irfft_f32` | `irfft($x, $norm, $n)` |
| [`irfft_u`](#irfft_u) | `irfft_u_f32` | `irfft_u($x, $std_dev, $norm, $n)` |
| [`fft_scratch_len`](#fft_scratch_len) | `fft_scratch_len_f32` | `fft_scratch_len($n)` |
| [`next_fast_len`](#next_fast_len) | `next_fast_len_f32` | `next_fast_len($n)` |
| [`fftn`](#fftn) | `fftn_f32` | `fftn($x, $shape, $axes, $direction, $norm)` |
| [`fftn_u`](#fftn_u) | `fftn_u_f32` | `fftn_u($x, $std_dev, $shape, $axes, $direction, $norm)` |
| [`fftfreq`](#fftfreq) | `fftfreq_f32` | `fftfreq($spacing, $n)` |
| [`rfftfreq`](#rfftfreq) | `rfftfreq_f32` | `rfftfreq($n, $spacing)` |
| [`fftshift`](#fftshift) | `fftshift_f32` | `fftshift($x, $shape, $axes)` |
| [`ifftshift`](#ifftshift) | `ifftshift_f32` | `ifftshift($x, $shape, $axes)` |
| [`real_transform`](#real_transform) | `real_transform_f32` | `real_transform($x, $kind, $norm)` |
| [`inverse_real_transform`](#inverse_real_transform) | `inverse_real_transform_f32` | `inverse_real_transform($x, $kind, $norm)` |
| [`real_transform_u`](#real_transform_u) | `real_transform_u_f32` | `real_transform_u($x, $std_dev, $kind, $norm)` |
| [`transform_axes`](#transform_axes) | `transform_axes_f32` | `transform_axes($x, $shape, $kinds, $norm)` |
| [`transform_axes_u`](#transform_axes_u) | `transform_axes_u_f32` | `transform_axes_u($x, $std_dev, $shape, $kinds, $norm)` |
| [`fft_batch`](#fft_batch) | `fft_batch_f32` | `fft_batch($x, $offsets, $direction, $norm)` |
| [`fft_batch_u`](#fft_batch_u) | `fft_batch_u_f32` | `fft_batch_u($x, $std_dev, $offsets, $direction, $norm)` |
| [`fftn_scratch_len`](#fftn_scratch_len) | `fftn_scratch_len_f32` | `fftn_scratch_len($shape, $axes)` |
| [`real_scratch_len`](#real_scratch_len) | `real_scratch_len_f32` | `real_scratch_len($n, $kind)` |
| [`transform_axes_scratch_len`](#transform_axes_scratch_len) | `transform_axes_scratch_len_f32` | `transform_axes_scratch_len($shape, $kinds)` |
| [`fft_batch_scratch_len`](#fft_batch_scratch_len) | `fft_batch_scratch_len_f32` | `fft_batch_scratch_len($offsets)` |
| [`rfftn`](#rfftn) | `rfftn_f32` | `rfftn($x, $shape, $axes, $norm)` |
| [`rfftn_u`](#rfftn_u) | `rfftn_u_f32` | `rfftn_u($x, $std_dev, $shape, $axes, $norm)` |
| [`irfftn`](#irfftn) | `irfftn_f32` | `irfftn($x, $shape, $axes, $norm)` |
| [`irfftn_u`](#irfftn_u) | `irfftn_u_f32` | `irfftn_u($x, $std_dev, $shape, $axes, $norm)` |
| [`hartley`](#hartley) | `hartley_f32` | `hartley($x, $norm)` |
| [`inverse_hartley`](#inverse_hartley) | `inverse_hartley_f32` | `inverse_hartley($x, $norm)` |
| [`hartley_u`](#hartley_u) | `hartley_u_f32` | `hartley_u($x, $std_dev, $norm)` |
| [`mdct`](#mdct) | `mdct_f32` | `mdct($x, $window)` |
| [`imdct`](#imdct) | `imdct_f32` | `imdct($x, $window)` |
| [`walsh_hadamard`](#walsh_hadamard) | `walsh_hadamard_f32` | `walsh_hadamard($x, $order, $norm)` |
| [`inverse_walsh_hadamard`](#inverse_walsh_hadamard) | `inverse_walsh_hadamard_f32` | `inverse_walsh_hadamard($x, $order, $norm)` |
| [`rfftn_scratch_len`](#rfftn_scratch_len) | `rfftn_scratch_len_f32` | `rfftn_scratch_len($shape, $axes)` |
| [`irfftn_scratch_len`](#irfftn_scratch_len) | `irfftn_scratch_len_f32` | `irfftn_scratch_len($shape, $axes)` |

### `polar`

**In plain words:** Turn a complex value and its variance into amplitude and phase, with standard deviations.

**Call:** `polar($value, $variance)` and `polar_f32($value, $variance)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| value | [re, im] | same as data | Complex value | Two numbers |
| variance | [re, im, cov] | data squared | Variance and covariance | Three numbers |

**Result:** A hash reference with amplitude, amplitude_std_dev, phase, phase_std_dev.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(polar);
my @r = polar([ 3, 4 ], [ 0.01, 0.01, 0 ]);
# {"amplitude" => 5,"amplitude_std_dev" => "0.1","phase" => "0.927295218001612","phase_std_dev" => "0.02"}
```

**Method:** First-order error propagation.

### `dft_direct`

**In plain words:** Compute the discrete Fourier transform with the direct sum.

**Call:** `dft_direct($x, $direction, $norm)` and `dft_direct_f32($x, $direction, $norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | array of [re, im] | data | Samples | At least 1 sample |
| direction | integer | none | 0 forward, 1 inverse | 0 or 1 |
| norm | integer | none | 0 backward, 1 ortho, 2 forward | 0 to 2 |

**Result:** An array reference of [re, im].

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(dft_direct);
my @r = dft_direct([ [ 1, 0 ], [ 2, 0 ], [ 3, 0 ], [ 4, 0 ] ], 0, 0);
# [[10,0],[-2,2],[-2,"-7.34788079488412e-16"],[-2,-2]]
```

**Method:** Direct O(n^2) sum.

### `dft_direct_u`

**In plain words:** Compute the direct transform and the variance of each output.

**Call:** `dft_direct_u($x, $std_dev, $direction, $norm)` and `dft_direct_u_f32($x, $std_dev, $direction, $norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | array of [re, im] | data | Samples | At least 1 sample |
| std_dev | array | data | Standard deviation per sample, or one value for all | 1 or n items |
| direction | integer | none | 0 forward, 1 inverse | 0 or 1 |
| norm | integer | none | Scaling mode | 0 to 2 |

**Result:** A list: the output array and the variance array of [re, im, cov].

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(dft_direct_u);
my @r = dft_direct_u([ [ 1, 0 ], [ 2, 0 ], [ 3, 0 ], [ 4, 0 ] ], [ [ 0.1, 0.1 ] ], 0, 0);
# [[10,0],[-2,2],[-2,"-7.34788079488412e-16"],[-2,-2]]
# [["0.04","0.04",0],["0.04","0.04",0],["0.04","0.04",0],["0.04","0.04",0]]
```

**Method:** Direct sum with propagated variance.

### `fft`

**In plain words:** Compute the fast Fourier transform of complex samples.

**Call:** `fft($x, $direction, $norm)` and `fft_f32($x, $direction, $norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | array of [re, im] | data | Samples | At least 1 sample |
| direction | integer | none | 0 forward, 1 inverse | 0 or 1 |
| norm | integer | none | 0 backward, 1 ortho, 2 forward | 0 to 2 |

**Result:** An array reference of [re, im].

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(fft);
my @r = fft([ [ 1, 0 ], [ 2, 0 ], [ 3, 0 ], [ 4, 0 ] ], 0, 0);
# [[10,0],[-2,2],[-2,0],[-2,-2]]
```

**Method:** Mixed-radix FFT.

### `fft_u`

**In plain words:** Compute the FFT and the variance of each output.

**Call:** `fft_u($x, $std_dev, $direction, $norm)` and `fft_u_f32($x, $std_dev, $direction, $norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | array of [re, im] | data | Samples | At least 1 sample |
| std_dev | array | data | Standard deviation per sample, or one value for all | 1 or n items |
| direction | integer | none | 0 forward, 1 inverse | 0 or 1 |
| norm | integer | none | Scaling mode | 0 to 2 |

**Result:** A list: the output array and the variance array.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(fft_u);
my @r = fft_u([ [ 1, 0 ], [ 2, 0 ], [ 3, 0 ], [ 4, 0 ] ], [ [ 0.1, 0.1 ] ], 0, 0);
# [[10,0],[-2,2],[-2,0],[-2,-2]]
# [["0.04","0.04",0],["0.04","0.04",0],["0.04","0.04",0],["0.04","0.04",0]]
```

**Method:** FFT with propagated variance.

### `rfft`

**In plain words:** Compute the FFT of real samples. The result has n/2+1 values.

**Call:** `rfft($x, $norm)` and `rfft_f32($x, $norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | array of numbers | data | Real samples | At least 1 sample |
| norm | integer | none | Scaling mode | 0 to 2 |

**Result:** An array reference of n/2+1 [re, im] values.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(rfft);
my @r = rfft([ 1, 2, 3, 4 ], 0);
# [[10,0],[-2,2],[-2,0]]
```

**Method:** Real-input FFT.

### `rfft_u`

**In plain words:** Compute the real FFT and the variance of each output.

**Call:** `rfft_u($x, $std_dev, $norm)` and `rfft_u_f32($x, $std_dev, $norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | array of numbers | data | Real samples | At least 1 sample |
| std_dev | array or number | data | Standard deviation | 1 or n items |
| norm | integer | none | Scaling mode | 0 to 2 |

**Result:** A list: the output array and the variance array.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(rfft_u);
my @r = rfft_u([ 1, 2, 3, 4 ], 0.1, 0);
# [[10,0],[-2,2],[-2,0]]
# [["0.04",0,0],["0.02","0.02",0],["0.04",0,0]]
```

**Method:** Real FFT with propagated variance.

### `irfft`

**In plain words:** Go back from n/2+1 complex values to n real values.

**Call:** `irfft($x, $norm, $n)` and `irfft_f32($x, $norm, $n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | array of [re, im] | data | Half spectrum | n/2+1 values |
| norm | integer | none | Scaling mode | 0 to 2 |
| n | integer | samples | Length of the result | At least 1 |

**Result:** An array reference of n numbers.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(irfft);
my @r = irfft([ [ 10, 0 ], [ -2, 2 ], [ -2, 0 ] ], 0, 4);
# [1,2,3,4]
```

**Method:** Inverse real FFT.

### `irfft_u`

**In plain words:** Go back to real values and give the standard deviation of each.

**Call:** `irfft_u($x, $std_dev, $norm, $n)` and `irfft_u_f32($x, $std_dev, $norm, $n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | array of [re, im] | data | Half spectrum | n/2+1 values |
| std_dev | array | data | Standard deviation | 1 or n/2+1 items |
| norm | integer | none | Scaling mode | 0 to 2 |
| n | integer | samples | Length of the result | At least 1 |

**Result:** A list: the output and its standard deviation.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(irfft_u);
my @r = irfft_u([ [ 10, 0 ], [ -2, 2 ], [ -2, 0 ] ], [ [ 0.1, 0.1 ] ], 0, 4);
# [1,2,3,4]
# ["0.0612372435695795","0.0612372435695795","0.0612372435695795","0.0612372435695795"]
```

**Method:** Inverse real FFT with propagated error.

### `fft_scratch_len`

**In plain words:** Give the scratch size of an FFT.

**Call:** `fft_scratch_len($n)` and `fft_scratch_len_f32($n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| n | integer | samples | Length | At least 1 |

**Result:** An integer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(fft_scratch_len);
my @r = fft_scratch_len(8);
# 16
```

**Method:** Size rule of the C library.

### `next_fast_len`

**In plain words:** Give the next length that is a product of 2, 3 and 5.

**Call:** `next_fast_len($n)` and `next_fast_len_f32($n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| n | integer | samples | Length | At least 1 |

**Result:** An integer, at least n.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(next_fast_len);
my @r = next_fast_len(13);
# 15
```

**Method:** Search over 5-smooth numbers.

### `fftn`

**In plain words:** Compute a multi-axis FFT.

**Call:** `fftn($x, $shape, $axes, $direction, $norm)` and `fftn_f32($x, $shape, $axes, $direction, $norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | array of [re, im] | data | Row-major samples | Product of shape |
| shape | array of integers | samples | Size of each axis | Each at least 1 |
| axes | array of integers | none | Axes to transform | Valid axes |
| direction | integer | none | 0 forward, 1 inverse | 0 or 1 |
| norm | integer | none | Scaling mode | 0 to 2 |

**Result:** An array reference of [re, im].

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(fftn);
my @r = fftn([ [ 1, 0 ], [ 2, 1 ], [ 3, -1 ], [ 4, 0 ], [ 5, 2 ], [ 6, 0 ] ], [ 2, 3 ], [ 0, 1 ], 0, 0);
# [[21,2],["0.464101615137758","0.732050807568878"],["-6.46410161513775","-2.73205080756888"],[-9,-2],["-1.33226762955019e-15",1],["-1.4432899320127e-15",1]]
```

**Method:** One 1-D FFT per axis.

### `fftn_u`

**In plain words:** Compute a multi-axis FFT with variances.

**Call:** `fftn_u($x, $std_dev, $shape, $axes, $direction, $norm)` and `fftn_u_f32($x, $std_dev, $shape, $axes, $direction, $norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | array of [re, im] | data | Row-major samples | Product of shape |
| std_dev | array | data | Standard deviation | 1 or n items |
| shape | array of integers | samples | Size of each axis | Each at least 1 |
| axes | array of integers | none | Axes to transform | Valid axes |
| direction | integer | none | 0 forward, 1 inverse | 0 or 1 |
| norm | integer | none | Scaling mode | 0 to 2 |

**Result:** A list: the output and the variance array.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(fftn_u);
my @r = fftn_u([ [ 1, 0 ], [ 2, 1 ], [ 3, -1 ], [ 4, 0 ], [ 5, 2 ], [ 6, 0 ] ], [ [ 0.1, 0.1 ] ], [ 2, 3 ], [ 0, 1 ], 0, 0);
# [[21,2],["0.464101615137758","0.732050807568878"],["-6.46410161513775","-2.73205080756888"],[-9,-2],["-1.33226762955019e-15",1],["-1.4432899320127e-15",1]]
# [["0.06","0.06",0],["0.06","0.06",0],["0.06","0.06",0],["0.06","0.06",0],["0.06","0.06",0],["0.06","0.06",0]]
```

**Method:** N-D FFT with propagated variance.

### `fftfreq`

**In plain words:** Give the FFT sample frequencies.

**Call:** `fftfreq($spacing, $n)` and `fftfreq_f32($spacing, $n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| spacing | number | time | Sample spacing | Not zero |
| n | integer | samples | Count | At least 1 |

**Result:** An array reference of n numbers.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(fftfreq);
my @r = fftfreq(0.5, 4);
# [0,"0.5",-1,"-0.5"]
```

**Method:** Standard frequency layout.

### `rfftfreq`

**In plain words:** Give the real-FFT sample frequencies.

**Call:** `rfftfreq($n, $spacing)` and `rfftfreq_f32($n, $spacing)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| n | integer | samples | Count | At least 1 |
| spacing | number | time | Sample spacing | Not zero |

**Result:** An array reference of n/2+1 numbers.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(rfftfreq);
my @r = rfftfreq(8, 0.5);
# [0,"0.25","0.5","0.75",1]
```

**Method:** Standard frequency layout.

### `fftshift`

**In plain words:** Move the zero frequency to the centre.

**Call:** `fftshift($x, $shape, $axes)` and `fftshift_f32($x, $shape, $axes)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | array of [re, im] | data | Row-major samples | Product of shape |
| shape | array of integers | samples | Size of each axis | Each at least 1 |
| axes | array of integers | none | Axes to shift | Valid axes |

**Result:** A shifted copy.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(fftshift);
my @r = fftshift([ [ 1, 0 ], [ 2, 0 ], [ 3, 0 ], [ 4, 0 ] ], [4], [0]);
# [[3,0],[4,0],[1,0],[2,0]]
```

**Method:** Rotation by n/2.

### `ifftshift`

**In plain words:** Undo fftshift.

**Call:** `ifftshift($x, $shape, $axes)` and `ifftshift_f32($x, $shape, $axes)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | array of [re, im] | data | Row-major samples | Product of shape |
| shape | array of integers | samples | Size of each axis | Each at least 1 |
| axes | array of integers | none | Axes to shift | Valid axes |

**Result:** A shifted copy.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(ifftshift);
my @r = ifftshift([ [ 1, 0 ], [ 2, 0 ], [ 3, 0 ], [ 4, 0 ] ], [4], [0]);
# [[3,0],[4,0],[1,0],[2,0]]
```

**Method:** Rotation by -n/2.

### `real_transform`

**In plain words:** Compute a real-to-real transform (cosine or sine family).

**Call:** `real_transform($x, $kind, $norm)` and `real_transform_f32($x, $kind, $norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | array of numbers | data | Real samples | At least 1 sample |
| kind | integer | none | Transform kind: 0 to 3 are DCT I to IV, 4 to 7 are DST I to IV, 8 to 11 are DCT V to VIII, 12 to 15 are DST V to VIII | 0 to 15 |
| norm | integer | none | Scaling mode | 0 to 2 |

**Result:** An array reference of numbers.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(real_transform);
my @r = real_transform([ 1, 2, 3, 4 ], 2, 0);
# ["11.9996262760852","-9.10294321774922","2.61766184351065","-1.51434490184658"]
```

**Method:** Fast real transform.

### `inverse_real_transform`

**In plain words:** Undo a real-to-real transform.

**Call:** `inverse_real_transform($x, $kind, $norm)` and `inverse_real_transform_f32($x, $kind, $norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | array of numbers | data | Real samples | At least 1 sample |
| kind | integer | none | Transform kind: 0 to 3 are DCT I to IV, 4 to 7 are DST I to IV, 8 to 11 are DCT V to VIII, 12 to 15 are DST V to VIII | 0 to 15 |
| norm | integer | none | Scaling mode | 0 to 2 |

**Result:** An array reference of numbers.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(inverse_real_transform);
my @r = inverse_real_transform([ 1, 2, 3, 4 ], 2, 0);
# ["2.5","-0.788580507474738","-5.55111512312578e-17","-0.0560426911459954"]
```

**Method:** Inverse of real_transform.

### `real_transform_u`

**In plain words:** Compute a real-to-real transform with standard deviations.

**Call:** `real_transform_u($x, $std_dev, $kind, $norm)` and `real_transform_u_f32($x, $std_dev, $kind, $norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | array of numbers | data | Real samples | At least 1 sample |
| std_dev | array or number | data | Standard deviation | 1 or n items |
| kind | integer | none | Transform kind: 0 to 3 are DCT I to IV, 4 to 7 are DST I to IV, 8 to 11 are DCT V to VIII, 12 to 15 are DST V to VIII | 0 to 15 |
| norm | integer | none | Scaling mode | 0 to 2 |

**Result:** A list: the output and its standard deviation.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(real_transform_u);
my @r = real_transform_u([ 1, 2, 3, 4 ], 0.1, 2, 0);
# ["11.9996262760852","-9.10294321774922","2.61766184351065","-1.51434490184658"]
# ["0.264575131106459","0.264575131106459","0.264575131106459","0.264575131106459"]
```

**Method:** Propagated error.

### `transform_axes`

**In plain words:** Compute a mixed transform: one kind per axis.

**Call:** `transform_axes($x, $shape, $kinds, $norm)` and `transform_axes_f32($x, $shape, $kinds, $norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | array of [re, im] | data | Row-major samples | Product of shape |
| shape | array of integers | samples | Size of each axis | Each at least 1 |
| kinds | array of integers | none | Kind of each axis | Known kinds |
| norm | integer | none | Scaling mode | 0 to 2 |

**Result:** An array reference of [re, im].

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(transform_axes);
my @r = transform_axes([ [ 1, 0 ], [ 2, 1 ], [ 3, -1 ], [ 4, 0 ], [ 5, 2 ], [ 6, 0 ] ], [ 2, 3 ], [ 0, 0 ], 0);
# [[1,0],[2,1],[3,-1],[4,0],[5,2],[6,0]]
```

**Method:** One transform per axis.

### `transform_axes_u`

**In plain words:** Compute a mixed transform with variances.

**Call:** `transform_axes_u($x, $std_dev, $shape, $kinds, $norm)` and `transform_axes_u_f32($x, $std_dev, $shape, $kinds, $norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | array of [re, im] | data | Row-major samples | Product of shape |
| std_dev | array | data | Standard deviation | 1 or n items |
| shape | array of integers | samples | Size of each axis | Each at least 1 |
| kinds | array of integers | none | Kind of each axis | Known kinds |
| norm | integer | none | Scaling mode | 0 to 2 |

**Result:** A list: the output and the variance array.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(transform_axes_u);
my @r = transform_axes_u([ [ 1, 0 ], [ 2, 1 ], [ 3, -1 ], [ 4, 0 ], [ 5, 2 ], [ 6, 0 ] ], [ [ 0.1, 0.1 ] ], [ 2, 3 ], [ 0, 0 ], 0);
# [[1,0],[2,1],[3,-1],[4,0],[5,2],[6,0]]
# [["0.01","0.01",0],["0.01","0.01",0],["0.01","0.01",0],["0.01","0.01",0],["0.01","0.01",0],["0.01","0.01",0]]
```

**Method:** Propagated variance.

### `fft_batch`

**In plain words:** Compute many FFTs of rows in one call.

**Call:** `fft_batch($x, $offsets, $direction, $norm)` and `fft_batch_f32($x, $offsets, $direction, $norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | array of [re, im] | data | All rows joined | Last offset is n |
| offsets | array of integers | samples | Row bounds | Rising, start at 0 |
| direction | integer | none | 0 forward, 1 inverse | 0 or 1 |
| norm | integer | none | Scaling mode | 0 to 2 |

**Result:** An array reference of [re, im].

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(fft_batch);
my @r = fft_batch([ [ 1, 0 ], [ 2, 0 ], [ 3, 0 ], [ 4, 0 ] ], [ 0, 2, 4 ], 0, 0);
# [[3,0],[-1,0],[7,0],[-1,0]]
```

**Method:** One FFT per row.

### `fft_batch_u`

**In plain words:** Compute many FFTs with variances.

**Call:** `fft_batch_u($x, $std_dev, $offsets, $direction, $norm)` and `fft_batch_u_f32($x, $std_dev, $offsets, $direction, $norm)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | array of [re, im] | data | All rows joined | Last offset is n |
| std_dev | array | data | Standard deviation | 1 or n items |
| offsets | array of integers | samples | Row bounds | Rising, start at 0 |
| direction | integer | none | 0 forward, 1 inverse | 0 or 1 |
| norm | integer | none | Scaling mode | 0 to 2 |

**Result:** A list: the output and the variance array.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(fft_batch_u);
my @r = fft_batch_u([ [ 1, 0 ], [ 2, 0 ], [ 3, 0 ], [ 4, 0 ] ], [ [ 0.1, 0.1 ] ], [ 0, 2, 4 ], 0, 0);
# [[3,0],[-1,0],[7,0],[-1,0]]
# [["0.02","0.02",0],["0.02","0.02",0],["0.02","0.02",0],["0.02","0.02",0]]
```

**Method:** Propagated variance.

### `fftn_scratch_len`

**In plain words:** Give the scratch size of fftn.

**Call:** `fftn_scratch_len($shape, $axes)` and `fftn_scratch_len_f32($shape, $axes)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| shape | array of integers | samples | Size of each axis | Each at least 1 |
| axes | array of integers | none | Axes | Valid axes |

**Result:** An integer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(fftn_scratch_len);
my @r = fftn_scratch_len([ 2, 3 ], [ 0, 1 ]);
# 12
```

**Method:** Size rule of the C library.

### `real_scratch_len`

**In plain words:** Give the scratch size of a real transform.

**Call:** `real_scratch_len($n, $kind)` and `real_scratch_len_f32($n, $kind)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| n | integer | samples | Length | At least 1 |
| kind | integer | none | Transform kind: 0 to 3 are DCT I to IV, 4 to 7 are DST I to IV, 8 to 11 are DCT V to VIII, 12 to 15 are DST V to VIII | 0 to 15 |

**Result:** An integer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(real_scratch_len);
my @r = real_scratch_len(8, 2);
# 64
```

**Method:** Size rule of the C library.

### `transform_axes_scratch_len`

**In plain words:** Give the scratch size of transform_axes.

**Call:** `transform_axes_scratch_len($shape, $kinds)` and `transform_axes_scratch_len_f32($shape, $kinds)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| shape | array of integers | samples | Size of each axis | Each at least 1 |
| kinds | array of integers | none | Kinds | Known kinds |

**Result:** An integer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(transform_axes_scratch_len);
my @r = transform_axes_scratch_len([ 2, 3 ], [ 0, 0 ]);
# 0
```

**Method:** Size rule of the C library.

### `fft_batch_scratch_len`

**In plain words:** Give the scratch size of fft_batch.

**Call:** `fft_batch_scratch_len($offsets)` and `fft_batch_scratch_len_f32($offsets)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| offsets | array of integers | samples | Row bounds | Rising, start at 0 |

**Result:** An integer.

**Errors:**

| Exception | Cause | Fix |
| --- | --- | --- |
| `Math::RiceMath::SpectralCore::Error::InvalidInput` | An argument is out of range | Use a value inside the limits |
| `Math::RiceMath::SpectralCore::Error::Length` | Two lengths do not match | Give arrays of the right length |

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(fft_batch_scratch_len);
my @r = fft_batch_scratch_len([ 0, 2, 4 ]);
# 4
```

**Method:** Size rule of the C library.

## Errors

A C status that is not zero throws an object. Its class is a subclass of `Math::RiceMath::SpectralCore::Error`.

| Class | Status | Meaning |
| --- | --- | --- |
| `InvalidInput` | 1 | A value is out of range |
| `Length` | 2 | A length is wrong |
| `Overflow` | 3 | A size is too large |
| `NullPointer` | 4 | A pointer is null |
| `Internal` | 5 | An internal fault |
| `LibraryNotFound` | none | The C library file is missing |

Use `eval` and `->isa('Math::RiceMath::SpectralCore::Error')` to catch them.
The fields are `status`, `kind`, `kind_name`, `field` and `reason`.

## Number types

Perl numbers are `double`. The `_f32` functions pack them to `float` for the C library.

## Accuracy

The results have the same bits as the Rust core. The replay test checks this for every fixture row.

## Release notes

This is version 0.1.0.

## Help

Open an issue in the repository. See `perl/t/` for more calls.

## Technical notes

The dist is `perl/`. Lint steps: `perl -c`, `podchecker`, `perlcritic` (severity 3), `perltidy` and `prove -r perl/t`.
A lint exception is written as `## no critic (Policy::Name) -- reason`.
The example script is `perl/examples/example.pl`. The test `perl/t/20-docs.t` keeps this page equal to it.
The test `perl/t/21-dist.t` builds the dist in a temporary directory.

### `rfftn`

**In plain words:** Transform a real array along chosen axes. The last axis in axes keeps n/2+1 values.

**Call:** `rfftn($x, $shape, $axes, $norm)` and `rfftn_f32($x, $shape, $axes, $norm)`

**Inputs:** x: array of numbers (row-major, product of shape); shape: array of integers; axes: array of integers; norm: 0, 1 or 2. Units are those of the samples.

**Result:** An array reference of [re, im] pairs.

**Errors:** `Math::RiceMath::SpectralCore::Error::InvalidInput` for an empty or wrong-size input, a value that is not finite, or an axis outside the shape. `Math::RiceMath::SpectralCore::Error::Length` when two lengths do not match.

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(rfftn);
my $r = rfftn([1,2,3,4],[2,2],[0,1],0);
# [[10,0],[-2,0],[-4,0],[0,0]]
```

### `rfftn_u`

**In plain words:** The same as rfftn, with the variance of each output.

**Call:** `rfftn_u($x, $std_dev, $shape, $axes, $norm)` and `rfftn_u_f32($x, $std_dev, $shape, $axes, $norm)`

**Inputs:** x and std_dev: arrays of numbers in the unit of the samples (std_dev may have one item); shape, axes, norm as for rfftn. Units are those of the samples.

**Result:** The list ($out, $variance); a variance is [re, im, covariance].

**Errors:** `Math::RiceMath::SpectralCore::Error::InvalidInput` for an empty or wrong-size input, a value that is not finite, or an axis outside the shape. `Math::RiceMath::SpectralCore::Error::Length` when two lengths do not match.

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(rfftn_u);
my $r = rfftn_u([1,2,3,4],1,[2,2],[0,1],0);
# the variance has 4 items
```

### `irfftn`

**In plain words:** Undo rfftn. shape is the shape of the real result.

**Call:** `irfftn($x, $shape, $axes, $norm)` and `irfftn_f32($x, $shape, $axes, $norm)`

**Inputs:** x: array of [re, im] pairs (the half spectrum); shape, axes, norm as for rfftn. Units are those of the samples.

**Result:** An array reference of numbers, the product of shape long.

**Errors:** `Math::RiceMath::SpectralCore::Error::InvalidInput` for an empty or wrong-size input, a value that is not finite, or an axis outside the shape. `Math::RiceMath::SpectralCore::Error::Length` when two lengths do not match.

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(irfftn);
my $r = irfftn([[10,0],[-2,0],[-4,0],[0,0]],[2,2],[0,1],0);
# [1,2,3,4]
```

### `irfftn_u`

**In plain words:** The same as irfftn, with the standard uncertainty of each output.

**Call:** `irfftn_u($x, $std_dev, $shape, $axes, $norm)` and `irfftn_u_f32($x, $std_dev, $shape, $axes, $norm)`

**Inputs:** x: array of [re, im] pairs; std_dev: one value per pair; shape, axes, norm as for irfftn. Units are those of the samples.

**Result:** The list ($out, $out_std_dev).

**Errors:** `Math::RiceMath::SpectralCore::Error::InvalidInput` for an empty or wrong-size input, a value that is not finite, or an axis outside the shape. `Math::RiceMath::SpectralCore::Error::Length` when two lengths do not match.

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(irfftn_u);
my ($out, $out_std_dev) = irfftn_u([[10,0],[-2,0],[-4,0],[0,0]],[[0.1,0.1],[0.1,0.1],[0.1,0.1],[0.1,0.1]],[2,2],[0,1],0);
print 'irfftn_u: ', join( q{ }, map { sprintf '%.3f', $_ } @{$out} ), "\n";
```

```text
irfftn_u: 1.000 2.000 3.000 4.000
```

### `hartley`

**In plain words:** Hartley transform of a real array: the sum of x[j] times cas(2 pi j k / n), where cas is cos plus sin.

**Call:** `hartley($x, $norm)` and `hartley_f32($x, $norm)`

**Inputs:** x: array of numbers; norm: 0, 1 or 2. Units are those of the samples.

**Result:** An array reference of numbers of the same length.

**Errors:** `Math::RiceMath::SpectralCore::Error::InvalidInput` for an empty or wrong-size input, a value that is not finite, or an axis outside the shape. `Math::RiceMath::SpectralCore::Error::Length` when two lengths do not match.

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(hartley);
my $r = hartley([1,0,0,0],0);
# [1,1,1,1]
```

### `inverse_hartley`

**In plain words:** Undo hartley for the same norm.

**Call:** `inverse_hartley($x, $norm)` and `inverse_hartley_f32($x, $norm)`

**Inputs:** x: array of numbers; norm: 0, 1 or 2. Units are those of the samples.

**Result:** An array reference of numbers of the same length.

**Errors:** `Math::RiceMath::SpectralCore::Error::InvalidInput` for an empty or wrong-size input, a value that is not finite, or an axis outside the shape. `Math::RiceMath::SpectralCore::Error::Length` when two lengths do not match.

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(hartley inverse_hartley);
my $r = inverse_hartley(hartley([1,2,3,4],0),0);
print 'inverse_hartley: ', join( q{ }, map { sprintf '%.3f', $_ } @{$r} ), "\n";
```

```text
inverse_hartley: 1.000 2.000 3.000 4.000
```

### `hartley_u`

**In plain words:** The same as hartley, with the standard uncertainty of each output.

**Call:** `hartley_u($x, $std_dev, $norm)` and `hartley_u_f32($x, $std_dev, $norm)`

**Inputs:** x and std_dev: arrays of numbers in the unit of the samples; norm: 0, 1 or 2. Units are those of the samples.

**Result:** The list ($out, $out_std_dev).

**Errors:** `Math::RiceMath::SpectralCore::Error::InvalidInput` for an empty or wrong-size input, a value that is not finite, or an axis outside the shape. `Math::RiceMath::SpectralCore::Error::Length` when two lengths do not match.

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(hartley_u);
my $r = hartley_u([1,0,0,0],[1,1,1,1],0);
# [1,1,1,1] and [2,2,2,2]
```

### `mdct`

**In plain words:** Modified cosine transform of 2N samples to N values.

**Call:** `mdct($x, $window)` and `mdct_f32($x, $window)`

**Inputs:** x: array of 2N numbers; window: array of 2N numbers. Units are those of the samples.

**Result:** An array reference of N numbers.

**Errors:** `Math::RiceMath::SpectralCore::Error::InvalidInput` for an empty or wrong-size input, a value that is not finite, or an axis outside the shape. `Math::RiceMath::SpectralCore::Error::Length` when two lengths do not match.

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(mdct);
my $r = mdct([1,2,3,4],[1,1,1,1]);
# 2 numbers
```

### `imdct`

**In plain words:** Inverse of mdct: N values to 2N windowed samples. Blocks that overlap by N add to the signal for a Princen-Bradley window.

**Call:** `imdct($x, $window)` and `imdct_f32($x, $window)`

**Inputs:** x: array of N numbers; window: array of 2N numbers. Units are those of the samples.

**Result:** An array reference of 2N numbers.

**Errors:** `Math::RiceMath::SpectralCore::Error::InvalidInput` for an empty or wrong-size input, a value that is not finite, or an axis outside the shape. `Math::RiceMath::SpectralCore::Error::Length` when two lengths do not match.

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(imdct);
my $r = imdct([1,2],[1,1,1,1]);
# 4 numbers
```

### `walsh_hadamard`

**In plain words:** Walsh-Hadamard transform of a real array. The length is a power of 2.

**Call:** `walsh_hadamard($x, $order, $norm)` and `walsh_hadamard_f32($x, $order, $norm)`

**Inputs:** x: array of numbers; order: 0 natural or 1 sequency; norm: 0, 1 or 2. Units are those of the samples.

**Result:** An array reference of numbers of the same length.

**Errors:** `Math::RiceMath::SpectralCore::Error::InvalidInput` for an empty or wrong-size input, a value that is not finite, or an axis outside the shape. `Math::RiceMath::SpectralCore::Error::Length` when two lengths do not match.

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(walsh_hadamard);
my $r = walsh_hadamard([1,1,1,1],0,0);
# [4,0,0,0]
```

### `inverse_walsh_hadamard`

**In plain words:** Undo walsh_hadamard for the same order and norm.

**Call:** `inverse_walsh_hadamard($x, $order, $norm)` and `inverse_walsh_hadamard_f32($x, $order, $norm)`

**Inputs:** x: array of numbers; order: 0 or 1; norm: 0, 1 or 2. Units are those of the samples.

**Result:** An array reference of numbers of the same length.

**Errors:** `Math::RiceMath::SpectralCore::Error::InvalidInput` for an empty or wrong-size input, a value that is not finite, or an axis outside the shape. `Math::RiceMath::SpectralCore::Error::Length` when two lengths do not match.

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(inverse_walsh_hadamard);
my $r = inverse_walsh_hadamard([4,0,0,0],0,0);
# [1,1,1,1]
```

### `rfftn_scratch_len`

**In plain words:** Give the scratch length that rfftn needs. Perl makes the scratch itself.

**Call:** `rfftn_scratch_len($shape, $axes)` and `rfftn_scratch_len_f32($shape, $axes)`

**Inputs:** shape and axes: arrays of integers. Units are those of the samples.

**Result:** An integer.

**Errors:** `Math::RiceMath::SpectralCore::Error::InvalidInput` for an empty or wrong-size input, a value that is not finite, or an axis outside the shape. `Math::RiceMath::SpectralCore::Error::Length` when two lengths do not match.

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(rfftn_scratch_len);
my $r = rfftn_scratch_len([2,2],[0,1]);
# an integer above 0
```

### `irfftn_scratch_len`

**In plain words:** Give the scratch length that irfftn needs. Perl makes the scratch itself.

**Call:** `irfftn_scratch_len($shape, $axes)` and `irfftn_scratch_len_f32($shape, $axes)`

**Inputs:** shape and axes: arrays of integers. Units are those of the samples.

**Result:** An integer.

**Errors:** `Math::RiceMath::SpectralCore::Error::InvalidInput` for an empty or wrong-size input, a value that is not finite, or an axis outside the shape. `Math::RiceMath::SpectralCore::Error::Length` when two lengths do not match.

**Example:**

```perl
use Math::RiceMath::SpectralCore qw(irfftn_scratch_len);
my $r = irfftn_scratch_len([2,2],[0,1]);
# an integer above 0
```


## Example

Script `perl/examples/example.pl`:

```perl
package main;

use strict;
use warnings;

use FindBin ();
use lib "$FindBin::Bin/../lib";
use Math::RiceMath::SpectralCore qw(fft rfft rfftfreq next_fast_len polar);

my $y = fft( [ [ 1, 0 ], [ 2, 0 ], [ 3, 0 ], [ 4, 0 ] ], 0, 0 );
print 'fft: ', join( q{ }, map {"($_->[0], $_->[1])"} @{$y} ), "\n";

my $h = rfft( [ 1, 0, -1, 0 ], 0 );
print 'rfft: ', join( q{ }, map {"($_->[0], $_->[1])"} @{$h} ), "\n";

print 'rfftfreq: ',      join( q{ }, @{ rfftfreq( 8, 0.5 ) } ), "\n";
print 'next_fast_len: ', next_fast_len(13),                     "\n";

my $p = polar( [ 3, 4 ], [ 0.01, 0.01, 0 ] );
printf "polar: amplitude %.1f phase %.4f\n", $p->{amplitude}, $p->{phase};

my $ok = eval { fft( [ [ 1, 0 ], [ 2, 0 ] ], 5, 0 ); 1 };
if ( !$ok && ref $@ && $@->isa('Math::RiceMath::SpectralCore::Error') ) {
    print 'error: ', ref $@, ' status ', $@->status, "\n";
}

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
fft: (10, 0) (-2, 2) (-2, 0) (-2, -2)
rfft: (0, 0) (2, 0) (0, 0)
rfftfreq: 0 0.25 0.5 0.75 1
next_fast_len: 15
polar: amplitude 5.0 phase 0.9273
error: Math::RiceMath::SpectralCore::Error::InvalidInput status 1
```

---

https://justanyone.com

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
