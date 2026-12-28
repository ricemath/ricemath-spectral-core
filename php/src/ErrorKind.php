<?php

declare(strict_types=1);

namespace RiceMath\SpectralCore;

/** The kind of an error. `Library` means that the C library could not be loaded. */
enum ErrorKind: int
{
    case Library = 0;
    case InvalidInput = 1;
    case Length = 2;
    case Overflow = 3;
    case NullPointer = 4;
    case Internal = 5;
}
