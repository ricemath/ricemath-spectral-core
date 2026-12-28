<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\SpectralCore\ErrorKind;
use RiceMath\SpectralCore\SpectralCore;
use RiceMath\SpectralCore\SpectralCoreException;

/** Return the exception of a call, or fail when there is none. */
function thrown(callable $call, string $what): SpectralCoreException
{
    try {
        $call();
    } catch (SpectralCoreException $e) {
        return $e;
    }
    check(false, "no error for $what");
    throw new LogicException('unreachable');
}

$e = thrown(static fn () => SpectralCore::fftU([1, 0, 2, 0], [-1.0, -1.0]), 'a negative std_dev');
check($e->kind === ErrorKind::InvalidInput, 'negative std_dev: kind');
check($e->argument === 'std_dev', 'negative std_dev: argument ' . $e->argument);
check($e->reason !== '', 'negative std_dev: reason');
check(str_contains($e->getMessage(), 'std_dev'), 'the message names the argument');

$e = thrown(static fn () => SpectralCore::polar(0.0, 0.0, 1.0, 1.0, 0.0), 'a zero value');
check($e->kind === ErrorKind::InvalidInput && $e->argument === 'value', 'polar of zero: ' . $e->getMessage());

$e = thrown(static fn () => SpectralCore::fft([1.0, 2.0, 3.0]), 'an odd length');
check($e->kind === ErrorKind::Length, 'odd length: kind');

$e = thrown(static fn () => SpectralCore::walshHadamard([1, 2, 3]), 'a length that is not a power of two');
check($e->kind === ErrorKind::InvalidInput, 'walsh length: kind ' . $e->kind->name);

$e = thrown(static fn () => SpectralCore::mdct([1, 2, 3, 4], [1, 1, 1]), 'a wrong window');
check($e->kind === ErrorKind::Length, 'mdct window: kind ' . $e->kind->name);

$e = thrown(static fn () => SpectralCore::fftn([1, 0, 2, 0], [-1], [0]), 'a negative shape');
check($e->kind === ErrorKind::InvalidInput, 'negative shape: kind');

$e = thrown(static fn () => SpectralCore::fftn([1, 0, 2, 0], [3], [0]), 'a shape that does not fit');
check($e->kind === ErrorKind::Length, 'shape: kind ' . $e->kind->name);

check(ErrorKind::from(5) === ErrorKind::Internal, 'ErrorKind::from(5)');
echo "errors ok\n";
