<?php

declare(strict_types=1);

namespace RiceMath\SpectralCore;

/** The direction of a Fourier transform. */
enum Direction: int
{
    case Forward = 0;
    case Inverse = 1;
}
