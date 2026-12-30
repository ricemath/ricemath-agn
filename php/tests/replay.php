<?php

declare(strict_types=1);

// Replay the reference data of tests/data at the relative tolerance 1e-12 (the tolerance of the
// Java test). The data has only double values: the package has no float form.

require __DIR__ . '/check.php';

use RiceMath\Agn\AgnException;
use RiceMath\Agn\ErrorKind;

/** @return list<string> */
function data_files(): array
{
    $files = glob(root() . '/tests/data/*.tsv');
    sort($files);

    return $files;
}

function column(array $header, string ...$names): int
{
    foreach ($names as $name) {
        $at = array_search($name, $header, true);
        if ($at !== false) {
            return (int) $at;
        }
    }

    return -1;
}

/** Run one row; return false when the row is not for a plain function of numbers. */
function run_row(array $f, int $fc, int $sc, int $ac, int $vc, string $where): bool
{
    $parts = explode(';', $f[$ac]);
    foreach ($parts as $p) {
        if (!is_numeric($p)) {
            return false;
        }
    }
    $args = array_map('floatval', $parts);
    foreach (plain_methods() as $m) {
        $keyed = is_keyed($m);
        if ($m->getName() !== $f[$fc] || number_count($m) !== count($args) || $keyed === ($f[$sc] === '-')) {
            continue;
        }
        try {
            $got = $m->invoke(null, ...($keyed ? [$f[$sc], ...$args] : $args));
        } catch (AgnException $e) {
            if ($keyed && $e->kind === ErrorKind::ConfigUnknownSet) {
                return false;
            }
            throw $e;
        }
        close($got, (float) $f[$vc], 1e-12, "{$where} {$f[$fc]}");

        return true;
    }

    return false;
}

$replayed = 0;
$unmatched = [];
$done = [];
foreach (data_files() as $file) {
    $lines = explode("\n", rtrim((string) file_get_contents($file), "\n"));
    $header = explode("\t", $lines[0]);
    [$fc, $sc, $ac, $vc] = [column($header, 'function'), column($header, 'set'),
        column($header, 'args', 'inputs', 'arguments'), column($header, 'value')];
    if (min($fc, $sc, $ac, $vc) < 0) {
        continue;
    }
    $before = $replayed;
    foreach (array_slice($lines, 1) as $i => $line) {
        $f = explode("\t", $line);
        if (count($f) > $vc && run_row($f, $fc, $sc, $ac, $vc, basename($file) . ':' . ($i + 2))) {
            $replayed++;
            $done[$f[$fc]] = true;
        } elseif (count($f) > $vc) {
            $unmatched[$f[$fc]] = 'no plain call for the row (the inputs are not all numbers, or the set is not a key)';
        }
    }
    ok($replayed > $before, basename($file) . ': no row replayed');
}
ok($replayed > 100, "only {$replayed} rows replayed");
foreach ($unmatched as $name => $reason) {
    if (isset($done[$name])) {
        continue;
    }
    echo "not replayed: {$name}: {$reason}\n";
}
echo "rows replayed: {$replayed}\n";
finish('replay');
