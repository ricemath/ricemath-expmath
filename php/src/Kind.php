<?php

declare(strict_types=1);

namespace RiceMath\Expmath;

/** The kind of an error. The first six values are the C kinds; LoadFailed is for PHP only. */
enum Kind: int
{
    case Ok = 0;
    case InvalidInput = 1;
    case NoValue = 2;
    case NullPointer = 3;
    case Panic = 4;
    case UnknownError = 5;
    case LoadFailed = 6;
}
