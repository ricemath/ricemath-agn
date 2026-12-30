<?php

declare(strict_types=1);

namespace RiceMath\Agn;

/** A number with its standard deviation (0 means an exact number). */
final readonly class Measured
{
    public function __construct(public float $value, public float $stdDev = 0.0)
    {
    }
}

/** A warning on a result: its kind and the name of the input that caused it. */
final readonly class Caution
{
    public function __construct(public WarningKind $kind, public ?string $input)
    {
    }
}

/** A result with its standard deviation and a warning (null when there is none). */
final readonly class Uncertain
{
    public function __construct(public float $value, public float $stdDev, public ?Caution $warning)
    {
    }
}

/** The three parts of the uncertainty of a result and their total. */
final readonly class Budget
{
    public function __construct(
        public float $value,
        public float $fromInputs,
        public float $fromSettings,
        public float $scatter,
        public float $total,
        public ?Caution $warning,
    ) {
    }
}
