<?php

declare(strict_types=1);

// Given the loader places, when each one is chosen, then the library loads, or the exception names
// what was tried. Order: RICEMATH_EXPMATH_LIB, then php/lib/, then the system search.

require __DIR__ . '/common.php';

use RiceMath\Expmath\Native;

$library = getenv('RICEMATH_EXPMATH_LIB');
require_that(is_string($library) && is_file($library), 'RICEMATH_EXPMATH_LIB must name the built library');
$name = Native::libraryName();
$absent = sys_get_temp_dir() . '/expmath-absent-' . getmypid() . '/' . $name;

/** Run the child with the given environment; return its output. */
function child(array $env): string
{
    $base = array_merge(getenv(), ['LD_LIBRARY_PATH' => '', 'DYLD_LIBRARY_PATH' => '']);
    unset($base['RICEMATH_EXPMATH_LIB']);
    $command = [PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=-1', __DIR__ . '/loader_child.php'];
    $process = proc_open($command, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, null, array_merge($base, $env));
    require_that(is_resource($process), 'cannot start the child');
    $out = stream_get_contents($pipes[1]) . stream_get_contents($pipes[2]);
    proc_close($process);
    return $out;
}

require_that(str_contains(child(['RICEMATH_EXPMATH_LIB' => $library]), 'LOADED'), 'environment variable');

$missing = child(['RICEMATH_EXPMATH_LIB' => $absent]);
require_that(
    str_contains($missing, 'MISSING') && str_contains($missing, $absent) && str_contains($missing, 'lib'),
    'the message names the places: ' . $missing,
);

$placed = dirname(__DIR__) . '/lib/' . $name;
if (!file_exists($placed)) {
    $folder = dirname($placed);
    $made = false;
    if (!is_dir($folder)) {
        $made = mkdir($folder, 0777, true);
        require_that($made, 'cannot make php/lib');
    }
    copy($library, $placed);
    try {
        require_that(str_contains(child([]), 'LOADED'), 'php/lib');
        require_that(str_contains(child(['RICEMATH_EXPMATH_LIB' => $absent]), 'MISSING') === false, 'php/lib after a bad variable');
    } finally {
        unlink($placed);
        if ($made) {
            rmdir($folder);
        }
    }
}
require_that(str_contains(child([]), 'MISSING'), 'no library anywhere');
require_that(
    str_contains(child(['LD_LIBRARY_PATH' => dirname($library), 'DYLD_LIBRARY_PATH' => dirname($library)]), 'LOADED')
    || PHP_OS_FAMILY === 'Windows',
    'system search',
);
echo "PHP loader contract passed\n";
