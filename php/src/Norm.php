<?php

declare(strict_types=1);

namespace RiceMath\SpectralCore;

/** The scale of a transform. */
enum Norm: int
{
    case Backward = 0;
    case Ortho = 1;
    case Forward = 2;
}
