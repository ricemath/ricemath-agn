<?php

declare(strict_types=1);

namespace RiceMath\Agn;

/** The error of a call: the kind and the fields of the error detail of the C library. */
final class AgnException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly ?string $argument = null,
        public readonly ?string $reason = null,
        public readonly int $configLine = 0,
        public readonly int $status = 0,
        public readonly ?int $index = null,
    ) {
        $text = $kind->name . ($argument !== null ? " ({$argument})" : '') . ($reason !== null ? ": {$reason}" : '');
        parent::__construct($text, $status);
    }

    /** Make an error for a problem that is not a status of the C library. */
    public static function library(string $message): self
    {
        return new self(ErrorKind::Library, null, $message, 0, ErrorKind::Library->value);
    }
}
