<?php

declare(strict_types=1);

// Given the C headers, when read now, then each function has a PHP call or a line in
// php/not-in-this-package.tsv. With --header=PATH the test reads another header (for the
// self-check below).

require __DIR__ . '/common.php';

use RiceMath\Expmath\Expmath;

$headerPath = 'capi/include/ricemath_expmath.h';
foreach ($argv as $arg) {
    if (str_starts_with($arg, '--header=')) {
        $headerPath = substr($arg, 9);
    }
}
$header = str_starts_with($headerPath, '/') ? (string) file_get_contents($headerPath) : read_text($headerPath);
$source = read_text('php/src/Expmath.php');
$page = read_text('php/README.md');

$excluded = [];
foreach (explode("\n", read_text('php/not-in-this-package.tsv')) as $line) {
    if ($line === '' || $line[0] === '#') {
        continue;
    }
    $cells = explode("\t", $line);
    require_that(count($cells) === 2 && $cells[1] !== '', 'bad line in not-in-this-package.tsv: ' . $line);
    $excluded[$cells[0]] = $cells[1];
}

$count = preg_match_all(
    '/^(?:int32_t |const char \*)(rm_expmath_(\w+))\(/m',
    $header,
    $matches,
    PREG_SET_ORDER,
);
require_that($count > 0, 'no function found in the header ' . $headerPath);

$missing = [];
$wrapped = 0;
foreach ($matches as $match) {
    $cname = $match[1];
    $short = $match[2];
    if (isset($excluded[$cname])) {
        echo "not in this package: $cname: {$excluded[$cname]}\n";
        continue;
    }
    $method = php_name($short);
    $base = preg_replace('/_f32$/', '', $short);
    $called = method_exists(Expmath::class, $method) && str_contains($source, 'rm_expmath_' . $base);
    if (!$called) {
        $missing[] = $cname;
        continue;
    }
    if (!str_contains($page, '`' . $method . '`')) {
        $missing[] = $cname . ' (not in the table of php/README.md as ' . $method . ')';
        continue;
    }
    $wrapped++;
}
if ($missing !== []) {
    fail('no PHP call and no line in not-in-this-package.tsv for: ' . implode(', ', $missing));
}

// Self-check: a header with one more function must make this test fail and name the function.
if ($headerPath === 'capi/include/ricemath_expmath.h') {
    $temp = tempnam(sys_get_temp_dir(), 'expmath-header-');
    require_that($temp !== false, 'no temporary file');
    try {
        file_put_contents($temp, $header . "\nint32_t rm_expmath_zz_new_function(double x);\n");
        $command = [PHP_BINARY, '-d', 'ffi.enable=1', __FILE__, '--header=' . $temp];
        $process = proc_open($command, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes);
        require_that(is_resource($process), 'cannot start the self-check');
        $out = stream_get_contents($pipes[1]) . stream_get_contents($pipes[2]);
        $status = proc_close($process);
        require_that($status === 1 && str_contains($out, 'rm_expmath_zz_new_function'), 'self-check: ' . $out);
    } finally {
        unlink($temp);
    }
}
echo "PHP header coverage passed: $wrapped functions with a call, " . count($excluded) . " with a reason\n";
