<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

// The loader tries RICEMATH_SPECTRAL_CORE_LIB, then php/lib/, then the system search.
$lib = getenv('RICEMATH_SPECTRAL_CORE_LIB');
check(is_string($lib) && is_file($lib), 'RICEMATH_SPECTRAL_CORE_LIB names the built library');

/** Run a PHP child with the given library variable. @return array{int, string} */
function child(?string $lib): array
{
    $code = 'require ' . var_export(__DIR__ . '/bootstrap.php', true) . ';'
        . 'use RiceMath\SpectralCore\SpectralCore;'
        . 'try { echo count(SpectralCore::fft([1, 0, 2, 0])), "\n"; }'
        . ' catch (RiceMath\SpectralCore\SpectralCoreException $e) { echo $e->getMessage(), "\n"; exit(3); }';
    $env = $lib === null ? [] : ['RICEMATH_SPECTRAL_CORE_LIB' => $lib];
    $env['PATH'] = (string) getenv('PATH');
    $process = proc_open([PHP_BINARY, '-d', 'ffi.enable=1', '-r', $code], [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, null, $env);
    check(is_resource($process), 'the child starts');
    $out = (string) stream_get_contents($pipes[1]) . (string) stream_get_contents($pipes[2]);
    return [proc_close($process), $out];
}

[$code, $out] = child($lib);
check($code === 0 && trim($out) === '2', "the library loads from the variable: $out");

[$code, $out] = child('/nonexistent/libricemath_spectral_core_capi.so');
check($code === 3, 'a bad path and no other library is an error: ' . $out);
foreach (['RICEMATH_SPECTRAL_CORE_LIB', '/nonexistent/libricemath_spectral_core_capi.so', 'php/lib', 'system search'] as $part) {
    check(str_contains($out, $part), "the error names what was tried: $part");
}
echo "loader ok\n";
