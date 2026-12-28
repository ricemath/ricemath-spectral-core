<?php

declare(strict_types=1);

namespace RiceMath\SpectralCore;

/** Amplitude and phase (radians) with standard uncertainties. */
final readonly class Polar
{
    public function __construct(
        public float $amplitude,
        public float $amplitudeStdDev,
        public float $phase,
        public float $phaseStdDev,
    ) {
    }
}
