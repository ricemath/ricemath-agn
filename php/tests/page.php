<?php

declare(strict_types=1);

// The examples of php/README.md run, their output is the output on the page, and the function table is complete.

require __DIR__ . '/check.php';

$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
ok(str_starts_with($page, '<!-- user-page -->'), 'the page has no mark');
ok(!str_contains($page, '<!-- package: in preparation -->'), 'the page is still in preparation');
foreach (['ffi.enable', 'preload', '## Release notes', '## Errors'] as $word) {
    ok(str_contains($page, $word), "the page lacks: {$word}");
}
ok(preg_match('/composer require ricemath\//', $page) === 0, 'the page has a composer require command');
ok(preg_match('/(is|are) (on|in) (Maven Central|Packagist|NuGet)/i', $page) === 0, 'the page says a package is published');

$count = preg_match_all('/```php\n(.*?)```\n\n```output\n(.*?)```/s', $page, $found, PREG_SET_ORDER);
ok($count >= 3, "the page has {$count} examples");
$dir = sys_get_temp_dir() . '/rmagn-page-' . getmypid();
mkdir($dir . '/vendor', 0700, true);
file_put_contents($dir . '/vendor/autoload.php', "<?php\nrequire '" . dirname(__DIR__) . "/src/autoload.php';\n");
foreach ($found as $i => $block) {
    $file = $dir . "/example{$i}.php";
    file_put_contents($file, $block[1]);
    $command = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=E_ALL ' . escapeshellarg($file);
    $process = proc_open($command, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, $dir);
    $out = (string) stream_get_contents($pipes[1]);
    $err = (string) stream_get_contents($pipes[2]);
    $code = proc_close($process);
    ok($code === 0 && $err === '', "example {$i} failed: {$err}");
    ok($out === $block[2], "example {$i} output:\n{$out}want:\n{$block[2]}");
    unlink($file);
}
unlink($dir . '/vendor/autoload.php');
rmdir($dir . '/vendor');
rmdir($dir);

// Each function of the C headers has a line in the table: the forms share the line of the base function.
preg_match('/<!-- functions:start -->(.*?)<!-- functions:end -->/s', $page, $table);
$rows = $table[1] ?? '';
ok($rows !== '', 'the page has no function table');
preg_match_all('/^int32_t rm_agn_(\w+)\(/m', (string) file_get_contents(root() . '/capi/include/ricemath_agn.h'), $names);
$omitted = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) as $line) {
    [$name, $reason] = explode("\t", $line, 2);
    $omitted[$name] = $reason;
}
foreach ($names[1] as $name) {
    $numericBase = preg_replace('/_(f32|ratio|i64)$/', '', $name);
    if ($numericBase !== $name && in_array($numericBase, $names[1], true)
        && ($omitted[$name] ?? '') === 'the forms of this language come with its own task'
        && str_contains($rows, '](not-in-this-package.tsv)')) {
        continue;
    }
    $base = str_ends_with($name, '_batch') ? $name : (string) preg_replace('/_(with|u|propagate|budget)$/', '', $name);
    ok(str_contains($rows, "| `{$base}(") || str_contains($rows, "| `{$base}` |"), "{$name}: no line in the function table");
}
finish('page');
