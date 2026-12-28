<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\SpectralCore\Axis;
use RiceMath\SpectralCore\Direction;
use RiceMath\SpectralCore\Kind;
use RiceMath\SpectralCore\Norm;
use RiceMath\SpectralCore\Order;
use RiceMath\SpectralCore\SpectralCore;

// Replays the data that the Java ReplayTest replays, with the same tolerances.
// Argument: the fixture file (tests/fixtures/values.tsv).
$path = $argv[1] ?? dirname(__DIR__, 2) . '/tests/fixtures/values.tsv';
$lines = file($path, FILE_IGNORE_NEW_LINES) ?: [];

/** @return list<float> */
function nums(string $s): array
{
    return $s === '' ? [] : array_map('floatval', explode(',', $s));
}

/** @return list<int> */
function ints(string $s): array
{
    return array_map('intval', nums($s));
}

/**
 * @param list<float> $got
 * @param list<float> $want
 */
function near(array $got, array $want, float $eps, float $scale, string $what): void
{
    check(count($got) === count($want), $what . ': length ' . count($got) . ' != ' . count($want));
    $limit = $eps * PHP_FLOAT_EPSILON * $scale;
    foreach ($got as $i => $g) {
        check(abs($g - $want[$i]) <= $limit, "$what: $g != {$want[$i]} at $i");
    }
}

function directionOf(string $s): Direction
{
    return constant(Direction::class . '::' . ucfirst($s));
}

function normOf(string $s): Norm
{
    return constant(Norm::class . '::' . ucfirst($s));
}

/** @return list<Axis|Kind> */
function axes(string $s): array
{
    $out = [];
    foreach (explode(',', $s) as $name) {
        $out[] = preg_match('/^d[cs]t\d$/', $name) === 1
            ? constant(Kind::class . '::' . ucfirst($name))
            : constant(Axis::class . '::' . ucfirst($name));
    }
    return $out;
}

$counts = [];
foreach ($lines as $line) {
    if ($line === '' || $line[0] === '#' || str_starts_with($line, "function\t")) {
        continue;
    }
    $f = explode("\t", $line);
    $a = explode(';', $f[1]);
    $want = nums($f[3]);
    $scale = ($f[4] ?? '') === '' ? 1.0 : (float) $f[4];
    switch ($f[0]) {
        case 'dft':
            $x = nums($a[2]);
            near(SpectralCore::dftDirect($x, directionOf($a[0]), normOf($a[1])), $want, 8, $scale, 'dft_direct');
            near(SpectralCore::fft($x, directionOf($a[0]), normOf($a[1])), $want, 16, $scale, 'fft');
            near(SpectralCore::fft($x, directionOf($a[0]), normOf($a[1]), single: true), $want, 16 * 1.0e8, $scale, 'fft f32');
            break;
        case 'rfft':
            near(SpectralCore::rfft(nums($a[0])), $want, 16, $scale, 'rfft');
            break;
        case 'real_transform':
            near(SpectralCore::realTransform(nums($a[1]), constant(Kind::class . '::' . ucfirst($a[0]))), $want, 48, $scale, 'real_transform');
            break;
        case 'fftn':
            near(SpectralCore::fftn(nums($a[2]), ints($a[0]), ints($a[1])), $want, 16, $scale, 'fftn');
            break;
        case 'mixed':
            near(SpectralCore::transformAxes(nums($a[2]), ints($a[0]), axes($a[1])), $want, 16, $scale, 'transform_axes');
            break;
        case 'dft_u':
            $sd = nums($a[1]);
            $got = SpectralCore::dftDirectU(array_fill(0, count($sd), 0.0), $sd, directionOf($a[0]))->variance;
            if (directionOf($a[0]) === Direction::Inverse) {
                $n = count($sd) / 2.0;
                $got = array_map(static fn (float $v): float => $v * $n * $n, $got);
            }
            near($got, $want, 16, $scale, 'dft_direct_u');
            break;
        case 'fftfreq':
            near(SpectralCore::fftfreq((int) $a[0], (float) $a[1]), $want, 0, 1.0, 'fftfreq');
            break;
        case 'rfftfreq':
            near(SpectralCore::rfftfreq((int) $a[0], (float) $a[1]), $want, 0, 1.0, 'rfftfreq');
            break;
        case 'next_fast_len':
            check(SpectralCore::nextFastLen((int) $a[0]) === (int) $want[0], 'next_fast_len ' . $a[0]);
            break;
        case 'polar':
            $v = nums(str_replace(';', ',', $f[1]));
            $p = SpectralCore::polar($v[0], $v[1], $v[2], $v[3], $v[4]);
            foreach ([$p->amplitude, $p->amplitudeStdDev, $p->phase, $p->phaseStdDev] as $i => $g) {
                check(abs($g - $want[$i]) <= 1e-14 * (1 + abs($want[$i])), "polar $g != {$want[$i]}");
            }
            break;
        default:
            check(false, 'unknown fixture function ' . $f[0]);
    }
    $counts[$f[0]] = ($counts[$f[0]] ?? 0) + 1;
}
check(array_sum($counts) >= 200, 'too few rows: ' . array_sum($counts));

// The 32-bit forms of the other fixture rows: the same call with `single: true`.
$x = [1.0, 0.0, 2.0, 0.0, 3.0, 0.0, 4.0, 0.0];
near(SpectralCore::fft($x), [10, 0, -2, 2, -2, 0, -2, -2], 4, 10, 'example');
near(SpectralCore::fftn($x, [2, 2], [0, 1], single: true), SpectralCore::fftn($x, [2, 2], [0, 1]), 1.0e8, 40, 'fftn f32');
near(SpectralCore::transformAxes($x, [2, 2], [Axis::Fft, Kind::Dct2], single: true), SpectralCore::transformAxes($x, [2, 2], [Axis::Fft, Kind::Dct2]), 1.0e8, 40, 'transform_axes f32');

// Functions with no row in values.tsv: checked by an identity or a known value, not by fixture rows.
$real = [3.0, -1.0, 2.0, 5.0, 0.5, -2.0, 1.0, 4.0];
$id = static function (array $back, array $orig, string $what, bool $single = false): void {
    $scale = $single ? 1.0e8 : 1.0;
    near($back, $orig, 64 * $scale, 8.0, $what . ($single ? ' f32' : ''));
};
foreach ([false, true] as $s) {
    $id(SpectralCore::irfft(SpectralCore::rfft($real, single: $s), 8, single: $s), $real, 'irfft(rfft)', $s);
    $id(SpectralCore::irfftn(SpectralCore::rfftn($real, [2, 4], [0, 1], single: $s), [2, 4], [0, 1], single: $s), $real, 'irfftn(rfftn)', $s);
    $id(SpectralCore::inverseRealTransform(SpectralCore::realTransform($real, Kind::Dct2, single: $s), Kind::Dct2, single: $s), $real, 'inverse_real_transform', $s);
    $id(SpectralCore::inverseHartley(SpectralCore::hartley($real, single: $s), single: $s), $real, 'inverse_hartley', $s);
    $id(SpectralCore::inverseWalshHadamard(SpectralCore::walshHadamard($real, Order::Sequency, single: $s), Order::Sequency, single: $s), $real, 'inverse_walsh_hadamard', $s);
    $id(SpectralCore::ifftshift(SpectralCore::fftshift($x, [4], [0], single: $s), [4], [0], single: $s), $x, 'ifftshift(fftshift)', $s);
    $id(SpectralCore::fft(SpectralCore::fft($x, Direction::Forward, single: $s), Direction::Inverse, single: $s), $x, 'fft round trip', $s);
    $id(SpectralCore::fftBatch($x, [0, 1, 4], single: $s), array_merge(
        SpectralCore::fft(array_slice($x, 0, 2), single: $s),
        SpectralCore::fft(array_slice($x, 2), single: $s),
    ), 'fft_batch', $s);
    $win = array_fill(0, 8, 1.0);
    check(count(SpectralCore::mdct($real, $win, single: $s)) === 4, 'mdct length');
    check(count(SpectralCore::imdct([1.0, 2.0, 3.0, 4.0], $win, single: $s)) === 8, 'imdct length');
    $sd = [0.5, 0.5];
    $u = SpectralCore::fftU($x, $sd, single: $s);
    check(count($u->variance) === 12 && abs($u->variance[0] - 1.0) < 1e-6, 'fft_u variance');
    check(count(SpectralCore::rfftU($real, [0.1], single: $s)->variance) === 15, 'rfft_u');
    check(count(SpectralCore::irfftU([1.0, 0.0, 2.0, 0.0, 3.0, 0.0], [0.1, 0.1], 4, single: $s)->stdDev) === 4, 'irfft_u');
    check(count(SpectralCore::realTransformU($real, [0.1], Kind::Dst3, single: $s)->stdDev) === 8, 'real_transform_u');
    check(count(SpectralCore::fftnU($x, [0.1, 0.1], [2, 2], [0, 1], single: $s)->variance) === 12, 'fftn_u');
    check(count(SpectralCore::rfftnU($real, [0.1], [2, 4], [0, 1], single: $s)->variance) === 18, 'rfftn_u');
    check(count(SpectralCore::irfftnU(SpectralCore::rfftn($real, [2, 4], [0, 1], single: $s), [0.1, 0.1], [2, 4], [0, 1], single: $s)->stdDev) === 8, 'irfftn_u');
    check(count(SpectralCore::transformAxesU($x, [0.1, 0.1], [2, 2], [Axis::Ifft, Axis::None], single: $s)->variance) === 12, 'transform_axes_u');
    check(count(SpectralCore::fftBatchU($x, [0.1, 0.1], [0, 1, 4], single: $s)->variance) === 12, 'fft_batch_u');
    check(count(SpectralCore::hartleyU($real, [0.1], single: $s)->stdDev) === 8, 'hartley_u');
    check(count(SpectralCore::dftDirectU($x, [0.1, 0.1], single: $s)->variance) === 12, 'dft_direct_u');
}
near(SpectralCore::walshHadamard([1.0, 0.0, 0.0, 0.0]), [1, 1, 1, 1], 0, 1.0, 'walsh_hadamard');
near(SpectralCore::hartley([1.0, 0.0, 0.0, 0.0]), [1, 1, 1, 1], 0, 1.0, 'hartley');
near(SpectralCore::rfftn([1.0, 2.0, 3.0, 4.0], [2, 2], [0, 1]), [10, 0, -2, 0, -4, 0, 0, 0], 4, 10, 'rfftn');

$replayed = ['dft_direct', 'fft', 'rfft', 'real_transform', 'fftn', 'transform_axes', 'dft_direct_u', 'fftfreq', 'rfftfreq', 'next_fast_len', 'polar'];
$header = (string) file_get_contents(dirname(__DIR__, 2) . '/capi/include/ricemath_spectral_core.h');
preg_match_all('/^(?:int32_t|size_t) rm_spectralcore_(\w+)\(/m', $header, $found);
foreach (array_unique(array_map(static fn (string $n): string => preg_replace('/_f32$/', '', $n), $found[1])) as $name) {
    if (!in_array($name, $replayed, true)) {
        echo "NO-REPLAY-DATA: $name: values.tsv has no row for it; checked by an identity or a length test\n";
    }
}
echo 'replay ok: ' . array_sum($counts) . " rows\n";
