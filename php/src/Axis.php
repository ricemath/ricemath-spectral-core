<?php

declare(strict_types=1);

namespace RiceMath\SpectralCore;

/** What a mixed transform does on one axis. A cosine or sine kind is a `Kind`. */
enum Axis: int
{
    case None = 0;
    case Fft = 1;
    case Ifft = 2;
}
