<?php

declare(strict_types=1);

namespace RiceMath\Agn;

/** The link to the C library: the loader, the conversion of arguments and the error check. */
final class Native
{
    private static ?\FFI $ffi = null;

    private function __construct()
    {
    }

    /** Return the file name of the C library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_agn_capi.dylib',
            'Windows' => 'ricemath_agn_capi.dll',
            default => 'libricemath_agn_capi.so',
        };
    }

    /**
     * Return the places that the loader tries, in order: RICEMATH_AGN_LIB, the folder php/lib/,
     * then the search of the system.
     *
     * @return list<string>
     */
    public static function searchList(): array
    {
        $list = [];
        $env = getenv('RICEMATH_AGN_LIB');
        if (is_string($env) && $env !== '') {
            $list[] = $env;
        }
        $list[] = dirname(__DIR__) . '/lib/' . self::fileName();
        $list[] = self::fileName();

        return $list;
    }

    /**
     * Open the first library of the list.
     *
     * @param list<string> $paths
     */
    public static function open(array $paths): \FFI
    {
        $text = (string) file_get_contents(__DIR__ . '/declarations.h');
        $text = (string) preg_replace('~/\*.*?\*/~s', '', $text);
        $failed = [];
        foreach ($paths as $path) {
            if (basename($path) === $path || is_file($path)) {
                try {
                    return \FFI::cdef($text, $path);
                } catch (\FFI\Exception $e) {
                    $failed[] = $path . ' (' . $e->getMessage() . ')';
                    continue;
                }
            }
            $failed[] = $path . ' (no such file)';
        }
        throw AgnException::library('the C library was not loaded; tried: ' . implode('; ', $failed));
    }

    /** Return the FFI object of the C library; load it on the first use. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::open(self::searchList());
    }

    /** Forget the loaded library (for tests of the loader). */
    public static function reset(): void
    {
        self::$ffi = null;
    }

    /** Return a new error detail of the C library. */
    public static function detail(): \FFI\CData
    {
        return self::ffi()->new('rm_agn_detail');
    }

    /** Return the text of a pointer and a length of the C library, or null. */
    private static function text(?\FFI\CData $pointer, int $length): ?string
    {
        return $pointer === null ? null : \FFI::string($pointer, $length);
    }

    /** Throw the error of a call when the status is not 0. */
    public static function check(int $status, \FFI\CData $detail, ?int $index = null): void
    {
        if ($status === 0) {
            return;
        }
        throw new AgnException(
            ErrorKind::fromStatus($status),
            self::text($detail->argument, (int) $detail->argument_len),
            self::text($detail->reason, (int) $detail->reason_len),
            (int) $detail->line,
            $status,
            $index,
        );
    }

    /**
     * Convert the arguments: a Measured gives a structure, a list gives an array of double.
     *
     * @param list<mixed> $args
     * @return list<mixed>
     */
    private static function marshal(array $args): array
    {
        $ffi = self::ffi();
        $out = [];
        foreach ($args as $arg) {
            if ($arg instanceof Measured) {
                $m = $ffi->new('rm_agn_measured');
                $m->value = $arg->value;
                $m->std_dev = $arg->stdDev;
                $out[] = $m;
            } elseif (is_array($arg)) {
                $buffer = $ffi->new('double[' . max(count($arg), 1) . ']');
                $i = 0;
                foreach ($arg as $v) {
                    $buffer[$i++] = (float) $v;
                }
                $out[] = $buffer;
            } else {
                $out[] = $arg;
            }
        }

        return $out;
    }

    /**
     * Build the first arguments: the settings, the key with its length, then the values.
     *
     * @param list<mixed> $args
     * @return list<mixed>
     */
    private static function head(?Settings $settings, ?string $key, array $args): array
    {
        $out = [];
        if ($settings !== null) {
            $out[] = $settings->data;
        }
        if ($key !== null) {
            $out[] = $key;
            $out[] = strlen($key);
        }

        return [...$out, ...self::marshal($args)];
    }

    /**
     * Call a function that gives a number or a class code.
     *
     * @param list<mixed> $args
     */
    public static function plain(
        string $name,
        ?string $withName,
        ?Settings $settings,
        ?string $key,
        array $args,
        bool $integer,
    ): float|int {
        $ffi = self::ffi();
        $call = $settings !== null && $withName !== null ? $withName : $name;
        $out = $ffi->new($integer ? 'int32_t' : 'double');
        $detail = self::detail();
        $status = $ffi->$call(...self::head($settings, $key, $args), ...[\FFI::addr($out), \FFI::addr($detail)]);
        self::check($status, $detail);

        return $integer ? (int) $out->cdata : (float) $out->cdata;
    }

    private static function caution(int $kind, ?\FFI\CData $input, int $length): ?Caution
    {
        $warning = WarningKind::tryFrom($kind) ?? WarningKind::None;

        return $warning === WarningKind::None ? null : new Caution($warning, self::text($input, $length));
    }

    /**
     * Call a `_u` function.
     *
     * @param list<mixed> $args
     */
    public static function uncertain(string $name, ?Settings $settings, ?string $key, array $args): Uncertain
    {
        $ffi = self::ffi();
        $out = $ffi->new('rm_agn_uncertain');
        $detail = self::detail();
        $status = $ffi->$name(...self::head($settings, $key, $args), ...[\FFI::addr($out), \FFI::addr($detail)]);
        self::check($status, $detail);

        return new Uncertain(
            (float) $out->value,
            (float) $out->std_dev,
            self::caution((int) $out->warning_kind, $out->warning_input, (int) $out->warning_input_len),
        );
    }

    /**
     * Call a `_budget` function.
     *
     * @param list<mixed> $args
     */
    public static function budget(string $name, ?Settings $settings, ?string $key, array $args): Budget
    {
        $ffi = self::ffi();
        $out = $ffi->new('rm_agn_budget');
        $detail = self::detail();
        $status = $ffi->$name(...self::head($settings, $key, $args), ...[\FFI::addr($out), \FFI::addr($detail)]);
        self::check($status, $detail);

        return new Budget(
            (float) $out->value,
            (float) $out->from_inputs,
            (float) $out->from_settings,
            (float) $out->scatter,
            (float) $out->total,
            self::caution((int) $out->warning_kind, $out->warning_input, (int) $out->warning_input_len),
        );
    }

    /**
     * Call a `_propagate` function.
     *
     * @param list<Measured> $numbers
     * @param list<list<float>>|null $correlation one row for each number
     */
    public static function propagate(
        string $name,
        ?Settings $settings,
        ?string $key,
        array $numbers,
        ?array $correlation,
    ): Uncertain {
        $ffi = self::ffi();
        $count = count($numbers);
        $flat = null;
        if ($correlation !== null) {
            if (count($correlation) !== $count) {
                throw new \InvalidArgumentException("the correlation matrix needs {$count} rows");
            }
            $flat = [];
            foreach ($correlation as $row) {
                if (count($row) !== $count) {
                    throw new \InvalidArgumentException("each row of the correlation matrix needs {$count} numbers");
                }
                array_push($flat, ...array_map('floatval', $row));
            }
        }
        $values = array_map(static fn (Measured $m): float => $m->value, $numbers);
        $devs = array_map(static fn (Measured $m): float => $m->stdDev, $numbers);
        $out = $ffi->new('rm_agn_uncertain');
        $gradient = $ffi->new('double[' . max($count, 1) . ']');
        $detail = self::detail();
        $arrays = self::marshal([$values, $devs]);
        $matrix = $flat === null ? null : self::marshal([$flat])[0];
        $status = $ffi->$name(
            ...self::head($settings, $key, []),
            ...[$arrays[0], $arrays[1], $matrix, \FFI::addr($out), $gradient, \FFI::addr($detail)],
        );
        self::check($status, $detail);

        return new Uncertain(
            (float) $out->value,
            (float) $out->std_dev,
            self::caution((int) $out->warning_kind, $out->warning_input, (int) $out->warning_input_len),
        );
    }

    /**
     * Call a `_batch` function: the arrays must have the same length.
     *
     * @param list<mixed> $args
     * @return list<float|int>
     */
    public static function batch(string $name, ?Settings $settings, ?string $key, array $args, bool $integer): array
    {
        $ffi = self::ffi();
        $count = null;
        foreach ($args as $arg) {
            if (is_array($arg)) {
                $count ??= count($arg);
                if (count($arg) !== $count) {
                    throw new \InvalidArgumentException('the arrays of a batch call must have the same length');
                }
            }
        }
        $count ??= 0;
        $out = $ffi->new(($integer ? 'int32_t[' : 'double[') . max($count, 1) . ']');
        $failed = $ffi->new('size_t');
        $detail = self::detail();
        $status = $ffi->$name(
            ...self::head($settings, $key, $args),
            ...[$count, $out, \FFI::addr($failed), \FFI::addr($detail)],
        );
        self::check($status, $detail, $status === 0 ? null : (int) $failed->cdata);
        $result = [];
        for ($i = 0; $i < $count; $i++) {
            $result[] = $integer ? (int) $out[$i] : (float) $out[$i];
        }

        return $result;
    }
}
