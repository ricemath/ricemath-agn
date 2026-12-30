<?php

declare(strict_types=1);

// The loader tries RICEMATH_AGN_LIB, then php/lib/, then the search of the system; the error names what was tried.

require __DIR__ . '/check.php';

use RiceMath\Agn\AgnException;
use RiceMath\Agn\ErrorKind;
use RiceMath\Agn\Native;

$real = getenv('RICEMATH_AGN_LIB');
ok(is_string($real) && is_file($real), 'RICEMATH_AGN_LIB must name the built library for this test');

// The order of the search list.
$list = Native::searchList();
ok($list[0] === $real, 'the first place is RICEMATH_AGN_LIB');
ok(str_ends_with($list[1], '/php/lib/' . Native::fileName()), 'the second place is php/lib/');
ok($list[2] === Native::fileName(), 'the third place is the search of the system');

// An environment value that is not a file: the error names each place that was tried.
$missing = sys_get_temp_dir() . '/no-such-ricemath-library.so';
putenv('RICEMATH_AGN_LIB=' . $missing);
Native::reset();
try {
    Native::ffi();
    ok(is_file($list[1]) || is_file('/usr/lib/' . Native::fileName()), 'a missing library was loaded');
} catch (AgnException $e) {
    ok($e->kind === ErrorKind::Library, 'the kind of a load error is Library');
    ok(str_contains($e->getMessage(), $missing), 'the message names the value of RICEMATH_AGN_LIB');
    ok(str_contains($e->getMessage(), '/php/lib/'), 'the message names php/lib/');
    ok(str_contains($e->getMessage(), Native::fileName()), 'the message names the system search');
}

// A file that is not a library is refused with its name.
$text = tempnam(sys_get_temp_dir(), 'rmagn');
file_put_contents($text, 'not a library');
try {
    Native::open([$text]);
    ok(false, 'a text file was loaded');
} catch (AgnException $e) {
    ok(str_contains($e->getMessage(), $text), 'the message names the file that failed');
}
unlink($text);

// The right value loads, and a call works.
putenv('RICEMATH_AGN_LIB=' . $real);
Native::reset();
ok(RiceMath\Agn\Agn::eddington_ratio(1e45, 1e8) > 0.0, 'a call after the load');
finish('loader');
