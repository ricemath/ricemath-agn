<?php

declare(strict_types=1);

namespace RiceMath\Agn;

/** The settings of the library: the cited constants that a call uses. Change them with `set`. */
final class Settings
{
    private function __construct(public readonly \FFI\CData $data)
    {
    }

    /** Make the default settings. */
    public static function defaults(): self
    {
        $ffi = Native::ffi();
        $size = $ffi->new('size_t');
        $detail = Native::detail();
        Native::check($ffi->rm_agn_settings_size(\FFI::addr($size), \FFI::addr($detail)), $detail);
        $align = $ffi->new('size_t');
        Native::check($ffi->rm_agn_settings_align(\FFI::addr($align), \FFI::addr($detail)), $detail);
        // The block is a multiple of its alignment; the memory of PHP is aligned for 16 bytes.
        $unit = max((int) $align->cdata, 1);
        $block = $ffi->new('char[' . (intdiv(max((int) $size->cdata, 1) + $unit - 1, $unit) * $unit) . ']');
        Native::check($ffi->rm_agn_settings_default($block, \FFI::addr($detail)), $detail);

        return new self($block);
    }

    /** Set a key to a number with a standard deviation. Return the settings. */
    public function set(string $key, float $value, float $stdDev = 0.0): self
    {
        $detail = Native::detail();
        $status = Native::ffi()->rm_agn_settings_set($this->data, $key, strlen($key), $value, $stdDev, \FFI::addr($detail));
        Native::check($status, $detail);

        return $this;
    }

    /** Set a key to an exact fraction. Return the settings. */
    public function setFraction(string $key, int $numerator, int $denominator): self
    {
        $detail = Native::detail();
        $status = Native::ffi()->rm_agn_settings_set_fraction(
            $this->data,
            $key,
            strlen($key),
            $numerator,
            $denominator,
            \FFI::addr($detail),
        );
        Native::check($status, $detail);

        return $this;
    }

    /** Set a key to the value of a calibration set. Return the settings. */
    public function setNamed(string $key, string $setKey): self
    {
        $detail = Native::detail();
        $status = Native::ffi()->rm_agn_settings_set_named(
            $this->data,
            $key,
            strlen($key),
            $setKey,
            strlen($setKey),
            \FFI::addr($detail),
        );
        Native::check($status, $detail);

        return $this;
    }

    /** Apply settings in YAML text. Return the number of keys that were set. */
    public function applyYaml(string $yaml): int
    {
        $ffi = Native::ffi();
        $applied = $ffi->new('size_t');
        $detail = Native::detail();
        $status = $ffi->rm_agn_settings_apply_yaml($this->data, $yaml, strlen($yaml), \FFI::addr($applied), \FFI::addr($detail));
        Native::check($status, $detail);

        return (int) $applied->cdata;
    }

    /** Read a key: the value and its standard deviation. */
    public function get(string $key): Measured
    {
        $ffi = Native::ffi();
        $out = $ffi->new('rm_agn_measured');
        $detail = Native::detail();
        $status = $ffi->rm_agn_settings_get($this->data, $key, strlen($key), \FFI::addr($out), \FFI::addr($detail));
        Native::check($status, $detail);

        return new Measured((float) $out->value, (float) $out->std_dev);
    }

    /** Check that the settings are valid; throw an error when they are not. */
    public function validate(): void
    {
        $detail = Native::detail();
        Native::check(Native::ffi()->rm_agn_settings_validate($this->data, \FFI::addr($detail)), $detail);
    }
}
