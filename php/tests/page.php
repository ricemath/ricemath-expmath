<?php

declare(strict_types=1);

// Given the example on php/README.md, when it runs, then its output equals the output on the page.

require __DIR__ . '/common.php';

$page = read_text('php/README.md');
require_that(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says: in preparation');
require_that(
    preg_match('/```php\n(.*?)\n```/s', $page, $source) === 1
    && preg_match('/Output:\n\n```text\n(.*?)\n```/s', $page, $expected) === 1,
    'complete example missing',
);
$line = "require __DIR__ . '/vendor/autoload.php';";
require_that(str_contains($source[1], $line), 'the example must load the package with: ' . $line);
// In the repository there is no vendor folder: load the package files directly.
$code = str_replace($line, "require '" . dirname(__DIR__) . "/src/bootstrap.php';", $source[1]);
$file = tempnam(sys_get_temp_dir(), 'expmath-example-');
require_that($file !== false, 'no temporary file');
try {
    file_put_contents($file, $code);
    $command = [PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=-1', '-d', 'display_errors=1', $file];
    $process = proc_open($command, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes);
    require_that(is_resource($process), 'cannot start the example');
    $out = stream_get_contents($pipes[1]);
    $err = stream_get_contents($pipes[2]);
    $status = proc_close($process);
} finally {
    unlink($file);
}
require_that($status === 0 && $err === '', "the example failed ($status): $err");
require_that(str_replace("\r\n", "\n", trim($out)) === $expected[1], "example output differs:\n$out\nexpected:\n$expected[1]");
echo "PHP page example passed\n";
