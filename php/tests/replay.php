<?php

declare(strict_types=1);

// Given the native fixture results (the data that the Java test replays), when each row is called
// through the PHP package, then every result bit and every error agrees. The tolerance is the one
// of the Java test: exact bits. Argument 1 is the replay file (default target/php/replay.tsv).

require __DIR__ . '/common.php';

use RiceMath\Expmath\Expmath;
use RiceMath\Expmath\ExpmathException;
use RiceMath\Expmath\Kind;

const NAMES = [
    'cf_terms', 'convergents', 'cf_value', 'lll_reduce', 'hermite_normal_form',
    'smith_normal_form', 'integer_kernel', 'solve_integer', 'pade', 'pade_eval',
    'series_reciprocal', 'series_exp', 'series_log', 'pslq', 'find_poly',
    'identify_linear', 'sqrt_cf', 'pell', 'quadratic_cf', 'pell_negative', 'pell_nth',
    'pell_general', 'pell_general_next', 'farey_neighbors', 'simplest_between',
    'best_rational', 'rational_within',
];
const INPUT_KINDS = [
    'dd', 'i', 'i', 'di', 'di', 'ddi', 'ddi', 'dddi', 'd', 'd', 'd', 'd', 'd',
    'idd', 'didd', 'didd', 'id', 'i', 'iiid', 'i', 'id', 'iid', 'i', 'idd', 'idid', 'dd', 'dd',
];
const C_POSITIONS = [
    [0, 1], [0, 2, 4], [0], [0, 2], [0, 2], [0, 2, 3], [0, 2, 3], [0, 2, 3, 5],
    [0, 2, 4, 6], [0, 2, 4], [0, 2], [0, 2], [0, 2], [0, 2, 3, 4], [0, 1, 2, 3],
    [0, 1, 3, 4, 5], [0, 1], [0], [0, 1, 2, 3], [0], [0, 1], [0, 1, 2], [0, 1, 2],
    [0, 1, 2], [0, 1, 2, 3], [0, 1], [0, 1],
];
// These C functions have no separate 32-bit form: the same PHP method serves both precisions.
const SAME_METHOD = ['convergents', 'lll_reduce', 'sqrt_cf', 'pell'];

function method_for(string $name, bool $f32): string
{
    $parts = explode('_', $name);
    $camel = array_shift($parts) . implode('', array_map('ucfirst', $parts));
    return $camel . ($f32 && !in_array($name, SAME_METHOD, true) ? 'F32' : '');
}

function decode_hex(string $hex, string $kind): int|float
{
    $bytes = hex2bin(str_pad($hex, 16, '0', STR_PAD_LEFT));
    require_that($bytes !== false, 'bad hex ' . $hex);
    $format = $kind === 'i' ? 'J' : 'E';
    $value = unpack($format, $bytes);
    require_that(is_array($value), 'bad unpack');
    return $value[1];
}

function bits(mixed $value, string $kind): string
{
    if (is_bool($value)) {
        $value = $value ? 1.0 : 0.0;
    }
    return $kind === 'i' ? bin2hex(pack('J', (int) $value)) : bin2hex(pack('E', (float) $value));
}

/** @param list<int|float> $a @return list<int> */
function ints(array $a, int $start, int $end): array
{
    return array_map('intval', array_slice($a, $start, $end - $start));
}

/** @param list<int|float> $a @return list<float> */
function floats(array $a, int $start, int $end): array
{
    return array_map('floatval', array_slice($a, $start, $end - $start));
}

/**
 * Return the argument list of function n for the decoded row input.
 *
 * @param list<int|float> $a
 * @return list<mixed>
 */
function arguments(int $n, array $a): array
{
    $len = count($a);
    return match (true) {
        $n === 0 => [(float) $a[0], (int) $a[1]],
        $n === 1 => [ints($a, 0, $len), $len, $len],
        $n === 2 => [ints($a, 0, $len)],
        $n === 3 || $n === 4 => [ints($a, 1, $len), (int) $a[0]],
        $n === 5 || $n === 6 => [ints($a, 2, $len), (int) $a[0], (int) $a[1]],
        $n === 7 => [
            ints($a, 3, $len - (int) $a[1]), (int) $a[0],
            ints($a, $len - (int) $a[1], $len), (int) $a[2],
        ],
        $n === 8 => [floats($a, 3, $len), (int) $a[0], (int) $a[1], (int) $a[2]],
        $n === 9 => [
            floats($a, 2, 2 + (int) $a[1]), floats($a, 2 + (int) $a[1], $len), (float) $a[0],
        ],
        $n >= 10 && $n <= 12 => [floats($a, 0, $len), $len],
        $n === 13 => [floats($a, 2, $len), (int) $a[0], (int) $a[1], $len - 2],
        $n === 14 => [(float) $a[0], (int) $a[1], (int) $a[2], (int) $a[3]],
        $n === 15 => [(float) $a[0], floats($a, 3, $len), (int) $a[1], (int) $a[2], $len - 2],
        $n === 16 => [(int) $a[0], (int) $a[1]],
        $n === 17 || $n === 19 => [(int) $a[0]],
        $n === 18 => [(int) $a[0], (int) $a[1], (int) $a[2], (int) $a[3]],
        $n === 20 => [(int) $a[0], (int) $a[1]],
        $n === 21 || $n === 22 || $n === 23 => [(int) $a[0], (int) $a[1], (int) $a[2]],
        $n === 24 => [(int) $a[0], (int) $a[1], (int) $a[2], (int) $a[3]],
        $n === 25 => [(float) $a[0], (int) $a[1]],
        $n === 26 => [(float) $a[0], (float) $a[1]],
        default => fail("no arguments for function $n"),
    };
}

/**
 * Return the values to compare as pairs [value, kind]: scalars first, then buffers.
 *
 * @return list<array{0: mixed, 1: string}>
 */
function flatten(int $n, object|array|float $r): array
{
    $out = [];
    $add = static function (mixed $value, string $kind) use (&$out): void {
        $out[] = [$value, $kind];
    };
    $each = static function (array $list, string $kind) use (&$out): void {
        foreach ($list as $value) {
            $out[] = [$value, $kind];
        }
    };
    switch ($n) {
        case 0:
            $add($r->n, 'd'); $add($r->complete, 'd'); $each($r->terms, 'i');
            break;
        case 1:
            $each($r->p, 'i'); $each($r->q, 'i');
            break;
        case 2: case 9:
            $add($r, 'd');
            break;
        case 3:
            $add($r->swaps, 'd'); $each($r->basis, 'i');
            break;
        case 4:
            $add($r->count, 'd'); $each($r->a, 'i');
            break;
        case 5:
            $add($r->count, 'd'); $each($r->diag, 'i'); $each($r->a, 'i');
            break;
        case 6:
            $add($r->count, 'd'); $each($r->kernel, 'i');
            break;
        case 7: case 14: case 15:
            $each($r, 'i');
            break;
        case 8:
            $each($r->num, 'd'); $each($r->den, 'd');
            break;
        case 10: case 11: case 12:
            $each($r, 'd');
            break;
        case 13:
            $add($r->iterations, 'd'); $each($r->rel, 'i');
            break;
        case 16:
            $add($r->a0, 'i'); $add($r->period, 'd'); $each($r->terms, 'i');
            break;
        case 17: case 19: case 20: case 22:
            $add($r->x, 'i'); $add($r->y, 'i');
            break;
        case 18:
            $add($r->k, 'd'); $add($r->period, 'd'); $each($r->terms, 'i');
            break;
        case 21:
            $add($r->count, 'd'); $each($r->out, 'i');
            break;
        case 23:
            $add($r->leftNum, 'i'); $add($r->leftDen, 'd');
            $add($r->rightNum, 'i'); $add($r->rightDen, 'd');
            break;
        default:
            $add($r->p, 'i'); $add($r->q, 'd');
    }
    return $out;
}

function replay_row(string $line): void
{
    $c = explode("\t", $line);
    $n = (int) $c[2];
    $f32 = $c[1] === 'f32';
    $input = $c[4] === '-' ? [] : explode(',', $c[4]);
    $kinds = INPUT_KINDS[$n];
    $decoded = [];
    foreach ($input as $j => $hex) {
        $decoded[] = decode_hex($hex, $kinds[min($j, strlen($kinds) - 1)]);
    }
    $status = (int) $c[6];
    $method = method_for(NAMES[$n], $f32);
    try {
        $result = Expmath::$method(...arguments($n, $decoded));
        require_that($status === 0, "expected an error: $line");
        $actual = [];
        foreach (flatten($n, $result) as [$value, $kind]) {
            $actual[] = bits($value, $kind);
        }
        $expected = $c[5] === '-' ? '' : $c[5];
        require_that(implode(',', $actual) === $expected, "bits differ at $c[3] ($method)\n" . implode(',', $actual) . "\n$expected");
    } catch (ExpmathException $e) {
        require_that($status !== 0, "unexpected error $e for $line");
        require_that(Expmath::errorKind($status) === $e->kind, "kind $line");
        $position = $status >= 256 ? C_POSITIONS[$n][($status >> 8) - 1] : -1;
        require_that($e->position === $position, "position $line");
        require_that(($e->field === '' ? '-' : $e->field) === $c[7], "field $line: $e->field");
        require_that($e->reason !== '' && str_contains($e->getMessage(), $e->kind->name), 'error message');
        require_that(
            $e->set === 0 && $e->expected === 0 && $e->found === 0 && $e->index === 0
            && $e->expectedValue === 0.0 && $e->foundValue === 0.0,
            'detail numbers',
        );
    }
}

/** Given rows with variable output sizes, when called directly, then their fixture errors agree. */
function supplementary(string $file): int
{
    $count = 0;
    foreach (file($file, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if (!str_starts_with($line, "S\t")) {
            continue;
        }
        $skip = explode("\t", $line);
        $name = $skip[2];
        if ($name === 'constant' || $name === 'constant_dd') {
            continue;
        }
        [$path, $lineNo] = explode(':', $skip[1]);
        $rows = file(repo_root() . '/tests/' . $path, FILE_IGNORE_NEW_LINES);
        require_that(is_array($rows), "no fixture file $path");
        $row = explode("\t", $rows[(int) $lineNo - 1]);
        $f32 = str_contains($path, 'f32');
        $raw = explode(',', $row[2]);
        $tail = static fn (int $from): array => array_map('floatval', array_slice($raw, $from));
        $args = match (true) {
            str_starts_with($row[0], 'series_') => [$tail(1), (int) $raw[0]],
            $row[0] === 'convergents' => [array_map('intval', array_slice($raw, 2)), (int) $raw[0], (int) $raw[1]],
            $row[0] === 'pslq' => [$tail(2), (int) $raw[0], (int) $raw[1], count($raw) - 3],
            $row[0] === 'identify_linear' => [(float) $raw[3], $tail(4), (int) $raw[0], (int) $raw[1], count($raw) - 4],
            $row[0] === 'integer_kernel' => [[], (int) $raw[0], 0],
            $row[0] === 'solve_integer' => [[], (int) $raw[0], [], 0],
            default => fail("unhandled supplemental row: $line"),
        };
        $error = $row[count($row) === 5 ? 3 : 4];
        $field = substr($error, (int) strpos($error, ':') + 1);
        $method = method_for($row[0], $f32);
        try {
            Expmath::$method(...$args);
            fail("expected a fixture error: $line");
        } catch (ExpmathException $e) {
            require_that($e->kind === Kind::InvalidInput && $e->field === $field, "supplemental error: $line $e");
        }
        $count++;
    }
    require_that($count > 0, 'missing supplemental cases');
    return $count;
}

/** Given the constant rows, when called at each precision, then the stored bits agree. */
function constants(): int
{
    $count = 0;
    foreach ([false, true] as $f32) {
        $text = read_text('tests/fixtures/' . ($f32 ? 'cases_f32.tsv' : 'cases.tsv'));
        foreach (explode("\n", $text) as $line) {
            if (!str_starts_with($line, "constant\t") && !str_starts_with($line, "constant_dd\t")) {
                continue;
            }
            $row = explode("\t", $line);
            $c = (int) $row[2];
            if ($row[0] === 'constant_dd') {
                $dd = Expmath::constantDd($c);
                $actual = $row[3] === '0' ? $dd->hi : $dd->lo;
            } else {
                $actual = $f32 ? Expmath::constantF32($c) : Expmath::constant($c);
            }
            $expected = (float) $row[5];
            if ($f32 && $row[0] === 'constant') {
                $expected = unpack('f', pack('f', $expected))[1];
            }
            require_that(bits($actual, 'd') === bits($expected, 'd'), "constant $line");
            $count++;
        }
    }
    require_that($count >= 48, 'missing constant rows');
    return $count;
}

$file = $argv[1] ?? repo_root() . '/target/php/replay.tsv';
$lines = file($file, FILE_IGNORE_NEW_LINES);
require_that(is_array($lines) && $lines !== [], "no replay data in $file");
$covered = [];
$count = 0;
$ended = false;
foreach ($lines as $line) {
    require_that(!$ended, 'row after END');
    if (str_starts_with($line, 'END ')) {
        require_that($count === (int) substr($line, 4), 'END count');
        $ended = true;
    } elseif (str_starts_with($line, "R\t")) {
        replay_row($line);
        $covered[(int) explode("\t", $line)[2]] = true;
        $count++;
    } else {
        require_that(str_starts_with($line, "S\t"), 'unknown replay row');
    }
}
require_that($ended && count($covered) === count(NAMES), 'incomplete replay');
echo "PHP fixture replay passed: $count rows, exact bits (the tolerance of the Java test)\n";
echo 'PHP variable-buffer fixture errors passed: ' . supplementary($file) . " rows\n";
echo 'PHP constants passed: ' . constants() . " rows\n";
// Header functions with no replay data: the constants have the fixture rows above; these have none.
echo "no replay data: version, errorKind, errorKindName: no fixture rows; errors.php checks them\n";
