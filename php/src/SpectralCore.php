<?php

declare(strict_types=1);

namespace RiceMath\SpectralCore;

use FFI\CData;

/**
 * Fourier, cosine and sine transforms over the ricemath-spectral-core C library.
 *
 * A complex array holds re, im pairs, so it has an even length. Every method that takes `$single`
 * calls the 32-bit form of the C function when `$single` is true. The arrays that come back are
 * lists of PHP floats in both cases.
 */
final class SpectralCore
{
    private const MAX_ITEMS = 1 << 28;

    private function __construct()
    {
    }

    /**
     * Run one C transform. The C order is: input, standard uncertainty, mid arguments, output,
     * uncertainty output, scratch.
     *
     * @param array<int, int|float> $x the input
     * @param string $in 'r' for real input, 'c' for complex input
     * @param array<int, int|float>|null $second standard uncertainty or window, same kind as the input
     * @param list<int|CData> $mid the arguments between the input and the output
     * @param string $out 'r' for real output, 'c' for complex output
     * @param list<int|string>|null $scratch the scratch function and its arguments
     * @return list<float>|ComplexU|RealU
     */
    private static function run(
        string $function,
        bool $single,
        array $x,
        string $in,
        ?array $second,
        array $mid,
        string $out,
        int $nOut,
        bool $uncertain,
        ?array $scratch = null,
    ): array|ComplexU|RealU {
        $args = [];
        $nIn = $in === 'c' ? Native::pairs($x, 'x') : count($x);
        $args[] = $in === 'c' ? Native::complex($x, $single, 'x') : Native::real($x, $single);
        $args[] = $nIn;
        if ($second !== null) {
            $nSecond = $in === 'c' ? Native::pairs($second, 'std_dev') : count($second);
            $args[] = $in === 'c' ? Native::complex($second, $single, 'std_dev') : Native::real($second, $single);
            $args[] = $nSecond;
        }
        array_push($args, ...$mid);
        $value = Native::zeros(Native::type($out, $single), $nOut);
        array_push($args, $value, $nOut);
        $extra = null;
        if ($uncertain) {
            $extra = Native::zeros(Native::type($out === 'c' ? 'v' : 'r', $single), $nOut);
            array_push($args, $extra, $nOut);
        }
        if ($scratch !== null) {
            $name = (string) array_shift($scratch);
            $length = Native::size($name, ...$scratch);
            array_push($args, Native::zeros(Native::type('c', $single), $length), $length);
        }
        Native::call($function, $single, ...$args);
        $values = $out === 'c' ? Native::readComplex($value, $nOut) : Native::readReal($value, $nOut);
        if ($extra === null) {
            return $values;
        }
        return $out === 'c'
            ? new ComplexU($values, Native::readVariance($extra, $nOut))
            : new RealU($values, Native::readReal($extra, $nOut));
    }

    /**
     * Run a transform of complex values to complex values, with scratch of the fast transform.
     *
     * @param array<int, int|float> $x
     * @param array<int, int|float>|null $stdDev
     * @return list<float>|ComplexU
     */
    private static function complexFft(
        string $function,
        array $x,
        ?array $stdDev,
        Direction $direction,
        Norm $norm,
        bool $single,
        bool $fast,
    ): array|ComplexU {
        $n = Native::pairs($x, 'x');
        $scratch = $fast ? ['fft_scratch_len', $n] : null;
        $result = self::run($function, $single, $x, 'c', $stdDev, [$direction->value, $norm->value], 'c', $n, $stdDev !== null, $scratch);
        assert($result instanceof ComplexU || is_array($result));
        return $result;
    }

    /** @return int the number of items in a shape */
    private static function items(array $shape): int
    {
        $product = 1;
        foreach ($shape as $dimension) {
            if (!is_int($dimension) || $dimension < 0) {
                throw new SpectralCoreException(ErrorKind::InvalidInput, 'shape', 'must hold integers, not negative');
            }
            $product *= $dimension;
            if ($product > self::MAX_ITEMS) {
                throw new SpectralCoreException(ErrorKind::Overflow, 'shape', 'has too many items');
            }
        }
        return $product;
    }

    /** @return int the number of complex values of the half spectrum of a real array */
    private static function halfItems(array $shape, array $axes): int
    {
        $n = self::items($shape);
        $last = $axes === [] ? -1 : $axes[count($axes) - 1];
        if (!is_int($last) || $last < 0 || $last >= count($shape) || $shape[$last] === 0) {
            return $n;
        }
        return intdiv($n, $shape[$last]) * (intdiv($shape[$last], 2) + 1);
    }

    /**
     * The direct sum of the Fourier transform, for any length.
     *
     * @param array<int, int|float> $x complex samples (re, im pairs)
     * @return list<float> complex values (re, im pairs)
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function dftDirect(array $x, Direction $direction = Direction::Forward, Norm $norm = Norm::Backward, bool $single = false): array
    {
        $r = self::complexFft('dft_direct', $x, null, $direction, $norm, $single, false);
        return is_array($r) ? $r : $r->value;
    }

    /**
     * The direct sum of the Fourier transform, with uncertainty.
     *
     * @param array<int, int|float> $x complex samples (re, im pairs)
     * @param array<int, int|float> $stdDev one standard uncertainty for each sample, or one for all (complex pairs)
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function dftDirectU(array $x, array $stdDev, Direction $direction = Direction::Forward, Norm $norm = Norm::Backward, bool $single = false): ComplexU
    {
        $r = self::complexFft('dft_direct_u', $x, $stdDev, $direction, $norm, $single, false);
        assert($r instanceof ComplexU);
        return $r;
    }

    /**
     * The fast Fourier transform, for any length.
     *
     * @param array<int, int|float> $x complex samples (re, im pairs)
     * @return list<float> complex values (re, im pairs)
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function fft(array $x, Direction $direction = Direction::Forward, Norm $norm = Norm::Backward, bool $single = false): array
    {
        $r = self::complexFft('fft', $x, null, $direction, $norm, $single, true);
        return is_array($r) ? $r : $r->value;
    }

    /**
     * The fast Fourier transform, with uncertainty.
     *
     * @param array<int, int|float> $x complex samples (re, im pairs)
     * @param array<int, int|float> $stdDev one standard uncertainty for each sample, or one for all (complex pairs)
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function fftU(array $x, array $stdDev, Direction $direction = Direction::Forward, Norm $norm = Norm::Backward, bool $single = false): ComplexU
    {
        $r = self::complexFft('fft_u', $x, $stdDev, $direction, $norm, $single, true);
        assert($r instanceof ComplexU);
        return $r;
    }

    /**
     * The Fourier transform of real samples: n / 2 + 1 complex values.
     *
     * @param array<int, int|float> $x real samples
     * @return list<float> complex values (re, im pairs)
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function rfft(array $x, Norm $norm = Norm::Backward, bool $single = false): array
    {
        $n = count($x);
        $r = self::run('rfft', $single, $x, 'r', null, [$norm->value], 'c', $n === 0 ? 0 : intdiv($n, 2) + 1, false, ['fft_scratch_len', $n]);
        assert(is_array($r));
        return $r;
    }

    /**
     * The Fourier transform of real samples, with uncertainty.
     *
     * @param array<int, int|float> $x real samples
     * @param array<int, int|float> $stdDev one standard uncertainty for each sample, or one for all
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function rfftU(array $x, array $stdDev, Norm $norm = Norm::Backward, bool $single = false): ComplexU
    {
        $n = count($x);
        $r = self::run('rfft_u', $single, $x, 'r', $stdDev, [$norm->value], 'c', $n === 0 ? 0 : intdiv($n, 2) + 1, true, ['fft_scratch_len', $n]);
        assert($r instanceof ComplexU);
        return $r;
    }

    /**
     * The inverse of rfft: n real values from n / 2 + 1 complex values.
     *
     * @param array<int, int|float> $x complex values (re, im pairs)
     * @param int $n the number of real values in the result
     * @return list<float>
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function irfft(array $x, int $n, Norm $norm = Norm::Backward, bool $single = false): array
    {
        $r = self::run('irfft', $single, $x, 'c', null, [$norm->value], 'r', $n, false, ['fft_scratch_len', $n]);
        assert(is_array($r));
        return $r;
    }

    /**
     * The inverse of rfft, with uncertainty.
     *
     * @param array<int, int|float> $x complex values (re, im pairs)
     * @param array<int, int|float> $stdDev one standard uncertainty for each value, or one for all (complex pairs)
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function irfftU(array $x, array $stdDev, int $n, Norm $norm = Norm::Backward, bool $single = false): RealU
    {
        $r = self::run('irfft_u', $single, $x, 'c', $stdDev, [$norm->value], 'r', $n, true, ['fft_scratch_len', $n]);
        assert($r instanceof RealU);
        return $r;
    }

    /**
     * A cosine or sine transform (unnormalised form of scipy.fft).
     *
     * @param array<int, int|float> $x real samples
     * @return list<float>
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function realTransform(array $x, Kind $kind, Norm $norm = Norm::Backward, bool $single = false): array
    {
        $r = self::run('real_transform', $single, $x, 'r', null, [$kind->value, $norm->value], 'r', count($x), false, ['real_scratch_len', count($x), $kind->value]);
        assert(is_array($r));
        return $r;
    }

    /**
     * The inverse of a cosine or sine transform.
     *
     * @param array<int, int|float> $x real values
     * @return list<float>
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function inverseRealTransform(array $x, Kind $kind, Norm $norm = Norm::Backward, bool $single = false): array
    {
        $r = self::run('inverse_real_transform', $single, $x, 'r', null, [$kind->value, $norm->value], 'r', count($x), false, ['real_scratch_len', count($x), $kind->value]);
        assert(is_array($r));
        return $r;
    }

    /**
     * A cosine or sine transform, with uncertainty.
     *
     * @param array<int, int|float> $x real samples
     * @param array<int, int|float> $stdDev one standard uncertainty for each sample, or one for all
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function realTransformU(array $x, array $stdDev, Kind $kind, Norm $norm = Norm::Backward, bool $single = false): RealU
    {
        $r = self::run('real_transform_u', $single, $x, 'r', $stdDev, [$kind->value, $norm->value], 'r', count($x), true, ['real_scratch_len', count($x), $kind->value]);
        assert($r instanceof RealU);
        return $r;
    }

    /**
     * The mid arguments and the scratch call of a transform over some axes.
     *
     * @param array<int, int> $shape
     * @param array<int, int> $axes
     * @return array{list<int|CData>, list<int|string|CData>}
     */
    private static function axesArgs(array $shape, array $axes, string $scratch): array
    {
        $sh = Native::sizes($shape, 'shape');
        $ax = Native::sizes($axes, 'axes');
        return [[$sh, count($shape), $ax, count($axes)], [$scratch, $sh, count($shape), $ax, count($axes)]];
    }

    /**
     * The Fourier transform over some axes of an array in C order.
     *
     * @param array<int, int|float> $x complex samples (re, im pairs)
     * @param array<int, int> $shape the size of each dimension
     * @param array<int, int> $axes the dimensions to transform
     * @return list<float>
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function fftn(array $x, array $shape, array $axes, Direction $direction = Direction::Forward, Norm $norm = Norm::Backward, bool $single = false): array
    {
        [$mid, $scratch] = self::axesArgs($shape, $axes, 'fftn_scratch_len');
        $r = self::run('fftn', $single, $x, 'c', null, [...$mid, $direction->value, $norm->value], 'c', Native::pairs($x, 'x'), false, $scratch);
        assert(is_array($r));
        return $r;
    }

    /**
     * The Fourier transform over some axes, with uncertainty.
     *
     * @param array<int, int|float> $x complex samples (re, im pairs)
     * @param array<int, int|float> $stdDev one standard uncertainty for each sample, or one for all (complex pairs)
     * @param array<int, int> $shape
     * @param array<int, int> $axes
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function fftnU(array $x, array $stdDev, array $shape, array $axes, Direction $direction = Direction::Forward, Norm $norm = Norm::Backward, bool $single = false): ComplexU
    {
        [$mid, $scratch] = self::axesArgs($shape, $axes, 'fftn_scratch_len');
        $r = self::run('fftn_u', $single, $x, 'c', $stdDev, [...$mid, $direction->value, $norm->value], 'c', Native::pairs($x, 'x'), true, $scratch);
        assert($r instanceof ComplexU);
        return $r;
    }

    /**
     * The Fourier transform of real samples over some axes. The last of `$axes` has n / 2 + 1 bins.
     *
     * @param array<int, int|float> $x real samples
     * @param array<int, int> $shape
     * @param array<int, int> $axes
     * @return list<float> the half spectrum (re, im pairs)
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function rfftn(array $x, array $shape, array $axes, Norm $norm = Norm::Backward, bool $single = false): array
    {
        [$mid, $scratch] = self::axesArgs($shape, $axes, 'rfftn_scratch_len');
        $r = self::run('rfftn', $single, $x, 'r', null, [...$mid, $norm->value], 'c', self::halfItems($shape, $axes), false, $scratch);
        assert(is_array($r));
        return $r;
    }

    /**
     * The Fourier transform of real samples over some axes, with uncertainty.
     *
     * @param array<int, int|float> $x real samples
     * @param array<int, int|float> $stdDev one standard uncertainty for each sample, or one for all
     * @param array<int, int> $shape
     * @param array<int, int> $axes
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function rfftnU(array $x, array $stdDev, array $shape, array $axes, Norm $norm = Norm::Backward, bool $single = false): ComplexU
    {
        [$mid, $scratch] = self::axesArgs($shape, $axes, 'rfftn_scratch_len');
        $r = self::run('rfftn_u', $single, $x, 'r', $stdDev, [...$mid, $norm->value], 'c', self::halfItems($shape, $axes), true, $scratch);
        assert($r instanceof ComplexU);
        return $r;
    }

    /**
     * The inverse of rfftn. `$shape` is the shape of the real result.
     *
     * @param array<int, int|float> $x the half spectrum (re, im pairs)
     * @param array<int, int> $shape
     * @param array<int, int> $axes
     * @return list<float>
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function irfftn(array $x, array $shape, array $axes, Norm $norm = Norm::Backward, bool $single = false): array
    {
        [$mid, $scratch] = self::axesArgs($shape, $axes, 'irfftn_scratch_len');
        $r = self::run('irfftn', $single, $x, 'c', null, [...$mid, $norm->value], 'r', self::items($shape), false, $scratch);
        assert(is_array($r));
        return $r;
    }

    /**
     * The inverse of rfftn, with uncertainty.
     *
     * @param array<int, int|float> $x the half spectrum (re, im pairs)
     * @param array<int, int|float> $stdDev one standard uncertainty for each value, or one for all (complex pairs)
     * @param array<int, int> $shape
     * @param array<int, int> $axes
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function irfftnU(array $x, array $stdDev, array $shape, array $axes, Norm $norm = Norm::Backward, bool $single = false): RealU
    {
        [$mid, $scratch] = self::axesArgs($shape, $axes, 'irfftn_scratch_len');
        $r = self::run('irfftn_u', $single, $x, 'c', $stdDev, [...$mid, $norm->value], 'r', self::items($shape), true, $scratch);
        assert($r instanceof RealU);
        return $r;
    }

    /**
     * The mid arguments and the scratch call of a mixed transform.
     *
     * @param array<int, int> $shape
     * @param array<int, Axis|Kind> $kinds
     * @return array{list<int|CData>, list<int|string|CData>}
     */
    private static function kindsArgs(array $shape, array $kinds): array
    {
        $sh = Native::sizes($shape, 'shape');
        $codes = Native::zeros('int32_t', count($kinds));
        $i = 0;
        foreach ($kinds as $kind) {
            $codes[$i++] = $kind instanceof Kind ? 3 + $kind->value : $kind->value;
        }
        return [[$sh, count($shape), $codes, count($kinds)], ['transform_axes_scratch_len', $sh, count($shape), $codes, count($kinds)]];
    }

    /**
     * A different transform on each axis.
     *
     * @param array<int, int|float> $x complex samples (re, im pairs)
     * @param array<int, int> $shape
     * @param array<int, Axis|Kind> $kinds one item for each axis
     * @return list<float>
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function transformAxes(array $x, array $shape, array $kinds, Norm $norm = Norm::Backward, bool $single = false): array
    {
        [$mid, $scratch] = self::kindsArgs($shape, $kinds);
        $r = self::run('transform_axes', $single, $x, 'c', null, [...$mid, $norm->value], 'c', Native::pairs($x, 'x'), false, $scratch);
        assert(is_array($r));
        return $r;
    }

    /**
     * A different transform on each axis, with uncertainty.
     *
     * @param array<int, int|float> $x complex samples (re, im pairs)
     * @param array<int, int|float> $stdDev one standard uncertainty for each sample, or one for all (complex pairs)
     * @param array<int, int> $shape
     * @param array<int, Axis|Kind> $kinds one item for each axis
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function transformAxesU(array $x, array $stdDev, array $shape, array $kinds, Norm $norm = Norm::Backward, bool $single = false): ComplexU
    {
        [$mid, $scratch] = self::kindsArgs($shape, $kinds);
        $r = self::run('transform_axes_u', $single, $x, 'c', $stdDev, [...$mid, $norm->value], 'c', Native::pairs($x, 'x'), true, $scratch);
        assert($r instanceof ComplexU);
        return $r;
    }

    /**
     * The Fourier transform of rows of unequal length. Row i is the complex values `$offsets[i]` to `$offsets[i + 1]`.
     *
     * @param array<int, int|float> $x complex samples (re, im pairs)
     * @param array<int, int> $offsets
     * @return list<float>
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function fftBatch(array $x, array $offsets, Direction $direction = Direction::Forward, Norm $norm = Norm::Backward, bool $single = false): array
    {
        $off = Native::sizes($offsets, 'offsets');
        $r = self::run('fft_batch', $single, $x, 'c', null, [$off, count($offsets), $direction->value, $norm->value], 'c', Native::pairs($x, 'x'), false, ['fft_batch_scratch_len', $off, count($offsets)]);
        assert(is_array($r));
        return $r;
    }

    /**
     * The Fourier transform of rows of unequal length, with uncertainty.
     *
     * @param array<int, int|float> $x complex samples (re, im pairs)
     * @param array<int, int|float> $stdDev one standard uncertainty for each sample, or one for all (complex pairs)
     * @param array<int, int> $offsets
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function fftBatchU(array $x, array $stdDev, array $offsets, Direction $direction = Direction::Forward, Norm $norm = Norm::Backward, bool $single = false): ComplexU
    {
        $off = Native::sizes($offsets, 'offsets');
        $r = self::run('fft_batch_u', $single, $x, 'c', $stdDev, [$off, count($offsets), $direction->value, $norm->value], 'c', Native::pairs($x, 'x'), true, ['fft_batch_scratch_len', $off, count($offsets)]);
        assert($r instanceof ComplexU);
        return $r;
    }

    /**
     * The real Hartley transform.
     *
     * @param array<int, int|float> $x real samples
     * @return list<float>
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function hartley(array $x, Norm $norm = Norm::Backward, bool $single = false): array
    {
        $r = self::run('hartley', $single, $x, 'r', null, [$norm->value], 'r', count($x), false);
        assert(is_array($r));
        return $r;
    }

    /**
     * The inverse of the real Hartley transform.
     *
     * @param array<int, int|float> $x real values
     * @return list<float>
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function inverseHartley(array $x, Norm $norm = Norm::Backward, bool $single = false): array
    {
        $r = self::run('inverse_hartley', $single, $x, 'r', null, [$norm->value], 'r', count($x), false);
        assert(is_array($r));
        return $r;
    }

    /**
     * The real Hartley transform, with uncertainty.
     *
     * @param array<int, int|float> $x real samples
     * @param array<int, int|float> $stdDev one standard uncertainty for each sample, or one for all
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function hartleyU(array $x, array $stdDev, Norm $norm = Norm::Backward, bool $single = false): RealU
    {
        $r = self::run('hartley_u', $single, $x, 'r', $stdDev, [$norm->value], 'r', count($x), true);
        assert($r instanceof RealU);
        return $r;
    }

    /**
     * The modified discrete cosine transform: 2n samples and a window of 2n values give n coefficients.
     *
     * @param array<int, int|float> $x the samples
     * @param array<int, int|float> $window the window, chosen by the caller
     * @return list<float>
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function mdct(array $x, array $window, bool $single = false): array
    {
        $r = self::run('mdct', $single, $x, 'r', $window, [], 'r', intdiv(count($x), 2), false);
        assert(is_array($r));
        return $r;
    }

    /**
     * The inverse of mdct: n coefficients and a window of 2n values give 2n windowed samples.
     *
     * @param array<int, int|float> $x the coefficients
     * @param array<int, int|float> $window the window, chosen by the caller
     * @return list<float>
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function imdct(array $x, array $window, bool $single = false): array
    {
        $r = self::run('imdct', $single, $x, 'r', $window, [], 'r', 2 * count($x), false);
        assert(is_array($r));
        return $r;
    }

    /**
     * The Walsh-Hadamard transform of a power-of-two length.
     *
     * @param array<int, int|float> $x real samples
     * @return list<float>
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function walshHadamard(array $x, Order $order = Order::Natural, Norm $norm = Norm::Backward, bool $single = false): array
    {
        $r = self::run('walsh_hadamard', $single, $x, 'r', null, [$order->value, $norm->value], 'r', count($x), false);
        assert(is_array($r));
        return $r;
    }

    /**
     * The inverse of the Walsh-Hadamard transform.
     *
     * @param array<int, int|float> $x real values
     * @return list<float>
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function inverseWalshHadamard(array $x, Order $order = Order::Natural, Norm $norm = Norm::Backward, bool $single = false): array
    {
        $r = self::run('inverse_walsh_hadamard', $single, $x, 'r', null, [$order->value, $norm->value], 'r', count($x), false);
        assert(is_array($r));
        return $r;
    }

    /**
     * The sample frequencies of a complex transform of n values.
     *
     * @return list<float> n frequencies in 1 / (unit of `$spacing`)
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function fftfreq(int $n, float $spacing, bool $single = false): array
    {
        $out = Native::zeros(Native::type('r', $single), $n);
        Native::call('fftfreq', $single, $spacing, $out, $n);
        return Native::readReal($out, $n);
    }

    /**
     * The sample frequencies of a real transform of n values.
     *
     * @return list<float> n / 2 + 1 frequencies
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function rfftfreq(int $n, float $spacing, bool $single = false): array
    {
        $m = $n <= 0 ? 0 : intdiv($n, 2) + 1;
        $out = Native::zeros(Native::type('r', $single), $m);
        Native::call('rfftfreq', $single, $n, $spacing, $out, $m);
        return Native::readReal($out, $m);
    }

    /**
     * Move the zero frequency to the middle. It returns a new array.
     *
     * @param array<int, int|float> $x complex samples (re, im pairs)
     * @param array<int, int> $shape
     * @param array<int, int> $axes
     * @return list<float>
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function fftshift(array $x, array $shape, array $axes, bool $single = false): array
    {
        return self::shift('fftshift', $x, $shape, $axes, $single);
    }

    /**
     * Move the zero frequency back. It returns a new array.
     *
     * @param array<int, int|float> $x complex samples (re, im pairs)
     * @param array<int, int> $shape
     * @param array<int, int> $axes
     * @return list<float>
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function ifftshift(array $x, array $shape, array $axes, bool $single = false): array
    {
        return self::shift('ifftshift', $x, $shape, $axes, $single);
    }

    /**
     * @param array<int, int|float> $x
     * @param array<int, int> $shape
     * @param array<int, int> $axes
     * @return list<float>
     */
    private static function shift(string $function, array $x, array $shape, array $axes, bool $single): array
    {
        $n = Native::pairs($x, 'x');
        $buffer = Native::complex($x, $single, 'x');
        Native::call($function, $single, $buffer, $n, Native::sizes($shape, 'shape'), count($shape), Native::sizes($axes, 'axes'), count($axes));
        return Native::readComplex($buffer, $n);
    }

    /**
     * Amplitude and phase of a complex value, with standard uncertainties by the first derivative.
     * It throws for a value that is zero within its uncertainty.
     *
     * @param float $covariance the covariance of the real and imaginary parts
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function polar(float $re, float $im, float $varRe, float $varIm, float $covariance, bool $single = false): Polar
    {
        $ffi = Native::ffi();
        $value = $ffi->new(Native::type('c', $single));
        $value->re = $re;
        $value->im = $im;
        $variance = $ffi->new(Native::type('v', $single));
        $variance->re = $varRe;
        $variance->im = $varIm;
        $variance->covariance = $covariance;
        $out = $ffi->new('rm_spectralcore_polar' . ($single ? '32' : '64'));
        Native::call('polar', $single, $value, $variance, \FFI::addr($out));
        return new Polar((float) $out->amplitude, (float) $out->amplitude_std_dev, (float) $out->phase, (float) $out->phase_std_dev);
    }

    /**
     * The next length that is a product of 2, 3 and 5.
     *
     * @throws SpectralCoreException when the library rejects an input
     */
    public static function nextFastLen(int $n): int
    {
        $out = Native::zeros('size_t', 1);
        Native::call('next_fast_len', false, $n, $out);
        return (int) $out[0];
    }
}
