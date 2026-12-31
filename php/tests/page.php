<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

// Runs each php example of php/README.md and compares its output with the text block after it.
// Checks that the page names each C function and gives the install command before the source fallback.
$root = dirname(__DIR__, 2);
$page = (string) file_get_contents($root . '/php/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says: in preparation');
$install = strpos($page, 'composer require ricemath/spectral-core');
$fallback = strpos($page, 'If the registry does not have this version, build it from the source:');
check($install !== false, 'the page needs the Composer install command');
check($fallback !== false, 'the page needs the conditional source fallback');
check($install < $fallback, 'the Composer install command must precede the source fallback');
foreach (['Packagist', 'Maven Central', 'NuGet'] as $word) {
    check(!str_contains($page, $word), "the page names $word");
}

preg_match_all('/```php\n(.*?)```\n\nOutput:\n\n```text\n(.*?)```/s', $page, $blocks, PREG_SET_ORDER);
check(count($blocks) >= 2, 'the page needs the example and the error example, each with its output');
$dir = $root . '/target/php';
if (!is_dir($dir)) {
    mkdir($dir, 0777, true);
}
$lib = (string) getenv('RICEMATH_SPECTRAL_CORE_LIB');
foreach ($blocks as $n => [, $code, $expected]) {
    $code = str_replace("__DIR__ . '/vendor/autoload.php'", var_export(__DIR__ . '/bootstrap.php', true), $code);
    $file = "$dir/page_example_$n.php";
    file_put_contents($file, $code);
    $env = ['PATH' => (string) getenv('PATH'), 'RICEMATH_SPECTRAL_CORE_LIB' => $lib];
    $process = proc_open([PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=-1', $file], [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, null, $env);
    check(is_resource($process), 'the example starts');
    $out = (string) stream_get_contents($pipes[1]);
    $err = (string) stream_get_contents($pipes[2]);
    $status = proc_close($process);
    check($status === 0 && $err === '', "example $n failed: $err");
    check($out === $expected, "example $n: output differs\n--- page\n$expected--- got\n$out");
}

$header = (string) file_get_contents($root . '/capi/include/ricemath_spectral_core.h');
preg_match_all('/^(?:int32_t|size_t) rm_spectralcore_(\w+)\(/m', $header, $found);
foreach (array_unique(array_map(static fn (string $n): string => preg_replace('/_f32$/', '', $n), $found[1])) as $name) {
    $camel = lcfirst(str_replace('_', '', ucwords($name, '_')));
    $named = str_contains($page, "`$camel`") || str_contains($page, "`$name`");
    check($named, "the page has no line for $name");
}
echo 'page ok: ' . count($blocks) . " examples ran and agree\n";
