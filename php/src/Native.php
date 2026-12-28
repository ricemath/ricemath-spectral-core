<?php

declare(strict_types=1);

namespace RiceMath\SpectralCore;

use FFI;
use FFI\CData;
use Throwable;

/** The FFI object, the loader and the buffers. Internal: use `SpectralCore`. */
final class Native
{
    /** The environment variable that names the library file. */
    public const ENVIRONMENT = 'RICEMATH_SPECTRAL_CORE_LIB';
    private const BASE = 'ricemath_spectral_core_capi';
    private const MAX_ITEMS = 1 << 28;

    private static ?FFI $ffi = null;

    /** Return the FFI object. It loads the C library on the first call. */
    public static function ffi(): FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        if (!extension_loaded('ffi')) {
            throw new SpectralCoreException(ErrorKind::Library, 'ffi', 'the PHP extension ffi is not loaded');
        }
        $declarations = file_get_contents(__DIR__ . '/declarations.h');
        if ($declarations === false) {
            throw new SpectralCoreException(ErrorKind::Library, 'declarations', 'cannot read declarations.h');
        }
        $tried = [];
        foreach (self::candidates() as [$label, $name]) {
            try {
                self::$ffi = FFI::cdef($declarations, $name);
                return self::$ffi;
            } catch (Throwable $e) {
                $tried[] = $label . ' (' . $name . '): ' . $e->getMessage();
            }
        }
        $reason = 'the C library was not found. Tried: ' . implode('; ', $tried)
            . '. Set ' . self::ENVIRONMENT . ' to the path of the file, or check ffi.enable.';
        throw new SpectralCoreException(ErrorKind::Library, 'library', $reason);
    }

    /** @return list<array{string, string}> the places to try, in order */
    private static function candidates(): array
    {
        $file = match (PHP_OS_FAMILY) {
            'Darwin' => 'lib' . self::BASE . '.dylib',
            'Windows' => self::BASE . '.dll',
            default => 'lib' . self::BASE . '.so',
        };
        $found = [];
        $env = getenv(self::ENVIRONMENT);
        if (is_string($env) && $env !== '') {
            $found[] = [self::ENVIRONMENT, $env];
        }
        $found[] = ['php/lib', dirname(__DIR__) . '/lib/' . $file];
        $found[] = ['system search', $file];
        return $found;
    }

    /** Call a function that returns a status. The detail is added; a bad status throws. */
    public static function call(string $function, bool $single, mixed ...$args): void
    {
        $ffi = self::ffi();
        $detail = $ffi->new('rm_spectralcore_detail');
        $args[] = FFI::addr($detail);
        $name = 'rm_spectralcore_' . $function . ($single ? '_f32' : '');
        $status = $ffi->$name(...$args);
        if ($status !== 0) {
            $kind = ErrorKind::tryFrom($detail->kind) ?? ErrorKind::Internal;
            throw new SpectralCoreException(
                $kind,
                FFI::string($detail->argument),
                FFI::string($detail->reason),
            );
        }
    }

    /** Call a function that returns a size. */
    public static function size(string $function, mixed ...$args): int
    {
        $name = 'rm_spectralcore_' . $function;
        return (int) self::ffi()->$name(...$args);
    }

    /** Make a zero buffer: `$type` is a C type name, `$n` the number of items (at least one is kept). */
    public static function zeros(string $type, int $n): CData
    {
        if ($n < 0 || $n > self::MAX_ITEMS) {
            throw new SpectralCoreException(ErrorKind::Overflow, 'length', 'has too many items');
        }
        return self::ffi()->new($type . '[' . max(1, $n) . ']');
    }

    /** The C type of a real item, a complex item or a variance item. */
    public static function type(string $kind, bool $single): string
    {
        $bits = $single ? '32' : '64';
        return match ($kind) {
            'r' => $single ? 'float' : 'double',
            'c' => 'rm_spectralcore_c' . $bits,
            default => 'rm_spectralcore_variance' . $bits,
        };
    }

    /**
     * Copy real numbers into a C array.
     *
     * @param array<int, int|float> $values
     */
    public static function real(array $values, bool $single): CData
    {
        $buffer = self::zeros(self::type('r', $single), count($values));
        $i = 0;
        foreach ($values as $value) {
            $buffer[$i++] = (float) $value;
        }
        return $buffer;
    }

    /**
     * Copy complex numbers (re, im pairs) into a C array.
     *
     * @param array<int, int|float> $values
     */
    public static function complex(array $values, bool $single, string $argument): CData
    {
        $n = self::pairs($values, $argument);
        $buffer = self::zeros(self::type('c', $single), $n);
        $flat = array_values($values);
        for ($i = 0; $i < $n; $i++) {
            $buffer[$i]->re = (float) $flat[2 * $i];
            $buffer[$i]->im = (float) $flat[2 * $i + 1];
        }
        return $buffer;
    }

    /**
     * Return the number of complex values in re, im pairs.
     *
     * @param array<int, int|float> $values
     */
    public static function pairs(array $values, string $argument): int
    {
        if (count($values) % 2 !== 0) {
            throw new SpectralCoreException(ErrorKind::Length, $argument, 'length must be even (re, im pairs)');
        }
        return intdiv(count($values), 2);
    }

    /**
     * Copy sizes into a C array of size_t.
     *
     * @param array<int, int> $values
     */
    public static function sizes(array $values, string $argument): CData
    {
        $buffer = self::zeros('size_t', count($values));
        $i = 0;
        foreach ($values as $value) {
            if (!is_int($value) || $value < 0) {
                throw new SpectralCoreException(ErrorKind::InvalidInput, $argument, 'must hold integers, not negative');
            }
            $buffer[$i++] = $value;
        }
        return $buffer;
    }

    /**
     * Copy a C array of reals into a list.
     *
     * @return list<float>
     */
    public static function readReal(CData $buffer, int $n): array
    {
        $out = [];
        for ($i = 0; $i < $n; $i++) {
            $out[] = (float) $buffer[$i];
        }
        return $out;
    }

    /**
     * Copy a C array of complex values into a list of re, im pairs.
     *
     * @return list<float>
     */
    public static function readComplex(CData $buffer, int $n): array
    {
        $out = [];
        for ($i = 0; $i < $n; $i++) {
            $out[] = (float) $buffer[$i]->re;
            $out[] = (float) $buffer[$i]->im;
        }
        return $out;
    }

    /**
     * Copy a C array of variances into a list of re, im, covariance triples.
     *
     * @return list<float>
     */
    public static function readVariance(CData $buffer, int $n): array
    {
        $out = [];
        for ($i = 0; $i < $n; $i++) {
            $out[] = (float) $buffer[$i]->re;
            $out[] = (float) $buffer[$i]->im;
            $out[] = (float) $buffer[$i]->covariance;
        }
        return $out;
    }
}
