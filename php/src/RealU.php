<?php

declare(strict_types=1);

namespace RiceMath\SpectralCore;

/** A real result with its standard uncertainties. */
final readonly class RealU
{
    /**
     * @param list<float> $value
     * @param list<float> $stdDev
     */
    public function __construct(public array $value, public array $stdDev)
    {
    }
}
