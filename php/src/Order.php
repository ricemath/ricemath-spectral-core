<?php

declare(strict_types=1);

namespace RiceMath\SpectralCore;

/** The row order of the Walsh-Hadamard transform. */
enum Order: int
{
    case Natural = 0;
    case Sequency = 1;
}
