<?php

declare(strict_types=1);

// Shared helpers of the test programs: any PHP warning or deprecation is an error.

set_error_handler(static function (int $no, string $message, string $file, int $line): bool {
    throw new ErrorException($message, 0, $no, $file, $line);
});
error_reporting(E_ALL);

require_once dirname(__DIR__) . '/src/autoload.php';

/** @var int $failures */
$GLOBALS['failures'] = 0;

function ok(bool $condition, string $message): void
{
    if (!$condition) {
        $GLOBALS['failures']++;
        fwrite(STDERR, "FAIL: {$message}\n");
    }
}

function close(float $got, float $want, float $tolerance, string $message): void
{
    $scale = abs($want) === 0.0 ? 1.0 : abs($want);
    ok(abs($got - $want) <= $tolerance * $scale, "{$message}: got {$got}, want {$want}");
}

function root(): string
{
    return dirname(__DIR__, 2);
}

function finish(string $name): void
{
    if ($GLOBALS['failures'] > 0) {
        fwrite(STDERR, "{$name}: {$GLOBALS['failures']} failure(s)\n");
        exit(1);
    }
    echo "{$name}: ok\n";
}

/**
 * Return the plain methods of Agn: all arguments are numbers (a text first for a calibration set).
 *
 * @return list<ReflectionMethod>
 */
function plain_methods(): array
{
    $found = [];
    foreach ((new ReflectionClass(RiceMath\Agn\Agn::class))->getMethods(ReflectionMethod::IS_STATIC) as $m) {
        if (preg_match('/_(u|propagate|budget|batch)$/', $m->getName()) === 1) {
            continue;
        }
        $good = (string) $m->getReturnType() === 'float';
        foreach ($m->getParameters() as $i => $p) {
            $type = (string) $p->getType();
            $good = $good && ($type === 'float' || ($i === 0 && $type === 'string') || $type === '?RiceMath\Agn\Settings');
        }
        if ($good) {
            $found[] = $m;
        }
    }

    return $found;
}

/** Return true when the first parameter of the method is the key of a calibration set. */
function is_keyed(ReflectionMethod $m): bool
{
    $first = $m->getParameters()[0] ?? null;

    return $first !== null && (string) $first->getType() === 'string';
}

/** Return the number of numeric arguments of a plain method. */
function number_count(ReflectionMethod $m): int
{
    $count = 0;
    foreach ($m->getParameters() as $p) {
        if ((string) $p->getType() === 'float') {
            $count++;
        }
    }

    return $count;
}
