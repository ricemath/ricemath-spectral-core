<?php

declare(strict_types=1);

namespace RiceMath\SpectralCore;

/** A complex result with its variances. `value` is re, im pairs; `variance` is re, im, covariance triples. */
final readonly class ComplexU
{
    /**
     * @param list<float> $value
     * @param list<float> $variance
     */
    public function __construct(public array $value, public array $variance)
    {
    }
}
