<?php

declare(strict_types=1);

// Shared set-up of the plain test programs: all messages are errors, a failure exits with 1.

error_reporting(E_ALL);
set_error_handler(static function (int $no, string $message, string $file, int $line): bool {
    throw new ErrorException($message, 0, $no, $file, $line);
});

require_once dirname(__DIR__) . '/src/bootstrap.php';

function fail(string $message): never
{
    fwrite(STDERR, 'FAIL: ' . $message . "\n");
    exit(1);
}

function require_that(bool $condition, string $message): void
{
    if (!$condition) {
        fail($message);
    }
}

function repo_root(): string
{
    return dirname(__DIR__, 2);
}

/** Return the text of a file in the repository, or fail. */
function read_text(string $relative): string
{
    $text = file_get_contents(repo_root() . '/' . $relative);
    if ($text === false) {
        fail('cannot read ' . $relative);
    }
    return $text;
}

/** Return the PHP method name for a C function name without the rm_expmath_ prefix. */
function php_name(string $cname): string
{
    $f32 = str_ends_with($cname, '_f32');
    $base = $f32 ? substr($cname, 0, -4) : $cname;
    $parts = explode('_', $base);
    $name = array_shift($parts) . implode('', array_map('ucfirst', $parts));
    return $name . ($f32 ? 'F32' : '');
}
