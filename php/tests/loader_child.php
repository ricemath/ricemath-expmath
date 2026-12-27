<?php

declare(strict_types=1);

// Child of loader.php: --load prints LOADED; --missing prints MISSING and the message.

require dirname(__DIR__) . '/src/bootstrap.php';

use RiceMath\Expmath\Expmath;
use RiceMath\Expmath\ExpmathException;

try {
    echo Expmath::version() !== '' ? "LOADED\n" : "EMPTY\n";
} catch (ExpmathException $e) {
    echo "MISSING\n" . $e->getMessage() . "\n";
}
