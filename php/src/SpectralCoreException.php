<?php

declare(strict_types=1);

namespace RiceMath\SpectralCore;

use RuntimeException;

/** The one exception of the package. */
final class SpectralCoreException extends RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $argument,
        public readonly string $reason,
    ) {
        parent::__construct($kind->name . ": " . $argument . ": " . $reason);
    }
}
