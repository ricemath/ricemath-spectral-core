<?php

declare(strict_types=1);

namespace RiceMath\SpectralCore;

/** The kind of a real (cosine or sine) transform. */
enum Kind: int
{
    case Dct1 = 0;
    case Dct2 = 1;
    case Dct3 = 2;
    case Dct4 = 3;
    case Dst1 = 4;
    case Dst2 = 5;
    case Dst3 = 6;
    case Dst4 = 7;
    case Dct5 = 8;
    case Dct6 = 9;
    case Dct7 = 10;
    case Dct8 = 11;
    case Dst5 = 12;
    case Dst6 = 13;
    case Dst7 = 14;
    case Dst8 = 15;
}
