<?php

declare(strict_types=1);

// Load the package without Composer: require this file once.

require_once __DIR__ . '/Enums.php';
require_once __DIR__ . '/Results.php';

spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Agn\\';
    if (str_starts_with($class, $prefix)) {
        $file = __DIR__ . '/' . substr($class, strlen($prefix)) . '.php';
        if (is_file($file)) {
            require $file;
        }
    }
});
