<?php

declare(strict_types=1);

namespace RiceMath\Expmath;

/** The only exception of this package. It holds the fields of the C error detail. */
final class ExpmathException extends \RuntimeException
{
    public function __construct(
        public readonly Kind $kind,
        public readonly int $position,
        public readonly string $field,
        public readonly string $reason,
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
    ) {
        parent::__construct($kind->name . ': ' . $field . ': ' . $reason);
    }
}
