<?php

declare(strict_types=1);

error_reporting(E_ALL);
ini_set('display_errors', '1');
set_error_handler(static function (int $no, string $message, string $file, int $line): bool {
    fwrite(STDERR, "PHP diagnostic: $message in $file:$line\n");
    exit(1);
});

spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\SpectralCore\\';
    if (str_starts_with($class, $prefix)) {
        require __DIR__ . '/../src/' . substr($class, strlen($prefix)) . '.php';
    }
});

/** Count and report one check. */
function check(bool $ok, string $what): void
{
    if (!$ok) {
        fwrite(STDERR, "FAIL: $what\n");
        exit(1);
    }
}
