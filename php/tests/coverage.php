<?php

declare(strict_types=1);

// Each function of the C headers has a call in the wrapper or a line in php/not-in-this-package.tsv.

require __DIR__ . '/check.php';

/** @return list<string> the C names of the functions in a header text */
function header_names(string $text): array
{
    preg_match_all('/^int32_t (rm_agn_\w+)\(/m', $text, $found);

    return $found[1];
}

/** @return list<string> the C names that the wrapper source calls */
function called_names(string $dir): array
{
    $names = [];
    foreach (glob($dir . '/*.php') as $file) {
        $text = (string) file_get_contents($file);
        preg_match_all("/'(rm_agn_\\w+)'/", $text, $quoted);
        preg_match_all('/->(rm_agn_\w+)\(/', $text, $direct);
        array_push($names, ...$quoted[1], ...$direct[1]);
    }

    return array_values(array_unique($names));
}

/** @return array<string, string> the C name and the reason of each line of the table */
function left_out(string $path): array
{
    $rows = [];
    foreach (explode("\n", rtrim((string) file_get_contents($path), "\n")) as $line) {
        if ($line === '' || $line[0] === '#') {
            continue;
        }
        $cells = explode("\t", $line, 2);
        $rows['rm_agn_' . $cells[0]] = $cells[1] ?? '';
    }

    return $rows;
}

/** @return list<string> the functions with no call and no line in the table */
function uncovered(string $headerText, string $srcDir, string $tsv): array
{
    $names = header_names($headerText);
    if ($names === []) {
        throw new RuntimeException('no function found in the C header');
    }

    return array_values(array_diff($names, called_names($srcDir), array_keys(left_out($tsv))));
}

$header = (string) file_get_contents(root() . '/capi/include/ricemath_agn.h');
$src = dirname(__DIR__) . '/src';
$tsv = dirname(__DIR__) . '/not-in-this-package.tsv';
$names = header_names($header);
ok($names !== [], 'the header gives no function');
foreach (uncovered($header, $src, $tsv) as $name) {
    ok(false, "{$name}: no call in the wrapper and no line in php/not-in-this-package.tsv");
}
foreach (left_out($tsv) as $name => $reason) {
    ok(in_array($name, $names, true), "{$name}: the table names a function that is not in the header");
    ok(trim($reason) !== '', "{$name}: no reason");
    ok(!in_array($name, called_names($src), true), "{$name}: the wrapper calls it, so the table has no line for it");
}

// The check fails for a function with no call and no line, and it names the function.
$extra = $header . "\nint32_t rm_agn_function_for_the_test(double x, rm_agn_detail* detail);\n";
ok(uncovered($extra, $src, $tsv) === ['rm_agn_function_for_the_test'], 'a missing function is named');
try {
    uncovered('no function here', $src, $tsv);
    ok(false, 'a header with no function must fail');
} catch (RuntimeException) {
    ok(true, 'empty header');
}
echo count($names) . " functions in the header, " . count(left_out($tsv)) . " in the table\n";
finish('coverage');
