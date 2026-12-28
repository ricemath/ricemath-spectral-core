<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

// Every function of the C headers needs a call in the wrapper or a line in not-in-this-package.tsv.
$root = dirname(__DIR__, 2);
$header = file_get_contents($root . '/capi/include/ricemath_spectral_core.h');
check($header !== false, 'the C header can be read');
preg_match_all('/^(?:int32_t|size_t) rm_spectralcore_(\w+)\(/m', (string) $header, $found);
$names = $found[1];
check(count($names) > 0, 'the header has functions (found none)');

$source = '';
foreach (glob(dirname(__DIR__) . '/src/*.php') ?: [] as $file) {
    $source .= file_get_contents($file);
}
$excused = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
    if (str_starts_with($line, '#')) {
        continue;
    }
    $parts = explode("\t", $line);
    check(count($parts) === 2 && trim($parts[1]) !== '', "tsv line needs a function, a tab and a reason: $line");
    $excused[$parts[0]] = true;
}

$missing = [];
foreach ($names as $name) {
    $base = preg_replace('/_f32$/', '', $name);
    $called = str_contains($source, "'" . $base . "'");
    if (!$called && !isset($excused[$name]) && !isset($excused[$base])) {
        $missing[] = $name;
    }
}
if ($missing !== []) {
    fwrite(STDERR, 'FAIL: no PHP call and no line in not-in-this-package.tsv for: ' . implode(', ', $missing) . "\n");
    exit(1);
}
echo 'coverage ok: ' . count($names) . " C functions, each has a call or a reason\n";
