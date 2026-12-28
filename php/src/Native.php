<?php

declare(strict_types=1);

namespace RiceMath\Expmath;

use FFI;
use FFI\CData;

/** The loader of the C library and the helpers for its buffers. Not public API. */
final class Native
{
    private static ?FFI $ffi = null;

    public static function libraryName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Windows' => 'ricemath_expmath_capi.dll',
            'Darwin' => 'libricemath_expmath_capi.dylib',
            default => 'libricemath_expmath_capi.so',
        };
    }

    /** @return list<string> the places to try, in order */
    public static function candidates(): array
    {
        $list = [];
        $env = getenv('RICEMATH_EXPMATH_LIB');
        if ($env !== false && $env !== '') {
            $list[] = $env;
        }
        $list[] = dirname(__DIR__) . DIRECTORY_SEPARATOR . 'lib' . DIRECTORY_SEPARATOR
            . self::libraryName();
        $list[] = self::libraryName();
        return $list;
    }

    public static function ffi(): FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        if (!extension_loaded('ffi')) {
            throw new ExpmathException(Kind::LoadFailed, -1, '', 'the PHP extension ffi is not loaded');
        }
        $declarations = file_get_contents(__DIR__ . '/declarations.h');
        if ($declarations === false) {
            throw new ExpmathException(Kind::LoadFailed, -1, '', 'declarations.h cannot be read');
        }
        $tried = [];
        foreach (self::candidates() as $path) {
            $absolute = str_contains($path, DIRECTORY_SEPARATOR);
            if ($absolute && !is_file($path)) {
                $tried[] = $path . ' (no such file)';
                continue;
            }
            try {
                self::$ffi = FFI::cdef($declarations, $path);
                return self::$ffi;
            } catch (\Throwable $error) {
                $tried[] = $path . ' (' . $error->getMessage() . ')';
            }
        }
        $reason = 'the C library was not found; tried: ' . implode('; ', $tried);
        throw new ExpmathException(Kind::LoadFailed, -1, 'RICEMATH_EXPMATH_LIB', $reason);
    }

    /** Check that a value fits an unsigned 32-bit C argument. */
    public static function u32(int $value, string $field): int
    {
        if ($value < 0 || $value > 4294967295) {
            throw new ExpmathException(Kind::InvalidInput, -1, $field, 'must be from 0 to 4294967295');
        }
        return $value;
    }

    /** Check that a value is a usable buffer length. */
    public static function len(int $value, string $field): int
    {
        if ($value < 0 || $value > 0x7fffffff) {
            throw new ExpmathException(Kind::InvalidInput, -1, $field, 'must be from 0 to 2147483647');
        }
        return $value;
    }

    /** @param list<int|float> $values */
    public static function count(array|int $values, string $field): int
    {
        return is_int($values) ? self::len($values, $field) : count($values);
    }

    /**
     * Make a C buffer with a non-null pointer, also for length 0.
     *
     * @param array<int|float>|int $init a list of values, or a length for zeros
     */
    public static function buffer(string $ctype, array|int $init, string $field = 'buffer'): CData
    {
        $n = self::count($init, $field);
        $buffer = self::ffi()->new($ctype . '[' . max(1, $n) . ']');
        if (is_array($init)) {
            $i = 0;
            foreach ($init as $value) {
                if (!is_int($value) && !is_float($value)) {
                    throw new ExpmathException(Kind::InvalidInput, -1, $field, 'must hold numbers only');
                }
                $buffer[$i++] = str_contains($ctype, 'int') ? (int) $value : (float) $value;
            }
        }
        return $buffer;
    }

    /** @return list<int|float> */
    public static function toList(CData $buffer, int $n): array
    {
        $out = [];
        for ($i = 0; $i < $n; $i++) {
            $out[] = $buffer[$i];
        }
        return $out;
    }

    /** Make a one-value output cell. */
    public static function cell(string $ctype): CData
    {
        return self::ffi()->new($ctype . '[1]');
    }

    /** Call a C function; the error detail is added last. Throw when the code is not 0. */
    public static function call(string $name, mixed ...$args): void
    {
        $ffi = self::ffi();
        $detail = $ffi->new('rm_expmath_error_detail[1]');
        $code = $ffi->$name(...$args, ...[$detail]);
        if ($code !== 0) {
            throw self::error($code, $detail[0]);
        }
    }

    private static function error(int $code, CData $detail): ExpmathException
    {
        $ffi = self::ffi();
        $kind = Kind::tryFrom($ffi->rm_expmath_error_kind($code)) ?? Kind::UnknownError;
        $position = $code >= 256 ? ($code >> 8) - 1 : -1;
        return new ExpmathException(
            $kind,
            $position,
            \FFI::string($detail->field),
            \FFI::string($detail->reason),
            (int) $detail->set,
            (int) $detail->expected,
            (int) $detail->found,
            (int) $detail->index,
            (float) $detail->expected_value,
            (float) $detail->found_value,
        );
    }
}
