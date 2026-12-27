<?php

declare(strict_types=1);

// Given invalid inputs, when called, then the errors keep their details and later calls succeed.
// A notice or a deprecation message from PHP fails the test (see common.php).

require __DIR__ . '/common.php';

use RiceMath\Expmath\Expmath;
use RiceMath\Expmath\ExpmathException;
use RiceMath\Expmath\Kind;

try {
    Expmath::bestRational(NAN, 113);
    fail('NaN accepted');
} catch (ExpmathException $e) {
    require_that(
        $e->kind === Kind::InvalidInput && $e->field === 'x' && $e->position === 0 && $e->reason !== '',
        'input error detail',
    );
    require_that(str_contains($e->getMessage(), 'InvalidInput') && str_contains($e->getMessage(), 'x'), 'message');
}
try {
    Expmath::pell(4);
    fail('square accepted');
} catch (ExpmathException $e) {
    require_that($e->reason !== '', 'square reason');
}
try {
    Expmath::bestRational(1.0, 0x1_0000_0000);
    fail('u32 wrapped');
} catch (ExpmathException $e) {
    require_that($e->kind === Kind::InvalidInput && $e->field === 'max_den', 'u32 range');
    require_that(str_contains($e->reason, '4294967295'), 'range reason');
}
try {
    Expmath::cfTerms(M_PI, -1);
    fail('negative length accepted');
} catch (ExpmathException $e) {
    require_that($e->kind === Kind::InvalidInput && $e->position === -1, 'negative length');
}
try {
    Expmath::cfValue([]);
    fail('empty terms accepted');
} catch (ExpmathException $e) {
    require_that($e->kind === Kind::InvalidInput, 'empty terms is an input error');
}
require_that(Expmath::bestRational(M_PI, 113)->p === 355, 'call after errors');
require_that(Expmath::sqrtCf(2, 0)->period === 1, 'empty non-null buffer');
// This denominator needs the full unsigned 32-bit range.
require_that(Expmath::bestRational(0.5, 0x8000_0000)->q === 2, 'unsigned max_den');
$terms = Expmath::cfTerms(M_PI, 4);
require_that($terms->n === 4 && $terms->terms[0] === 3, 'terms buffer');
require_that(Expmath::version() !== '', 'version');
require_that(Expmath::errorKind(1) === Kind::InvalidInput, 'errorKind');
require_that(Expmath::errorKindName(1) === 'invalid_input', 'errorKindName');
echo "PHP error contract passed\n";
