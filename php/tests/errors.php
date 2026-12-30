<?php

declare(strict_types=1);

// A NaN input is refused by every plain function; the error has a kind and the name of the argument.

require __DIR__ . '/check.php';

use RiceMath\Agn\Agn;
use RiceMath\Agn\AgnException;
use RiceMath\Agn\ErrorKind;
use RiceMath\Agn\Measured;
use RiceMath\Agn\Settings;

/** @return list<string> */
function set_keys(): array
{
    $keys = [];
    foreach (array_slice(explode("\n", rtrim((string) file_get_contents(root() . '/spec/calibrations/shipped.tsv'))), 1) as $line) {
        $keys[explode("\t", $line)[0]] = true;
    }

    return array_keys($keys);
}

$tested = 0;
foreach (plain_methods() as $m) {
    $nan = array_fill(0, number_count($m), NAN);
    $caught = null;
    foreach (is_keyed($m) ? set_keys() : ['-'] as $key) {
        try {
            $m->invoke(null, ...(is_keyed($m) ? [$key, ...$nan] : $nan));
            $caught = null;
        } catch (AgnException $e) {
            $caught = $e;
            if ($e->kind !== ErrorKind::ConfigUnknownSet) {
                break;
            }
        }
    }
    ok($caught !== null, $m->getName() . ': NaN input was accepted');
    if ($caught !== null) {
        ok($caught->kind !== ErrorKind::Unknown, $m->getName() . ': no kind');
        ok($caught->kind === ErrorKind::ConfigUnknownSet || ($caught->argument ?? '') !== '', $m->getName() . ': no argument name in ' . $caught->getMessage());
        $tested++;
    }
}
ok($tested > 20, "only {$tested} functions tested");

try {
    Agn::eddington_ratio(-1.0, 1e8);
    ok(false, 'a negative luminosity was accepted');
} catch (AgnException $e) {
    ok($e->kind === ErrorKind::OutOfRange && $e->argument === 'luminosity_bol_erg_s', 'eddington_ratio(-1, 1e8): ' . $e->getMessage());
    ok($e->status === 10 && $e->reason !== null && $e->configLine === 0, 'the fields of the detail');
}
try {
    Agn::eddington_ratio_u(new Measured(1e45, -1.0), new Measured(1e8, 0.0));
    ok(false, 'a negative standard deviation was accepted');
} catch (AgnException $e) {
    ok($e->kind === ErrorKind::BadStdDev, 'kind ' . $e->kind->name);
}
try {
    Agn::xray_bolometric_correction_propagate(new Measured(1e45, 1e44), [[1.0, 0.0]]);
    ok(false, 'a correlation matrix of the wrong size was accepted');
} catch (InvalidArgumentException) {
    ok(true, 'wrong size');
}
try {
    Settings::defaults()->set('no_such_key', 1.0);
    ok(false, 'an unknown key was accepted');
} catch (AgnException $e) {
    ok($e->kind === ErrorKind::ConfigUnknownKey, 'config kind ' . $e->kind->name);
}
ok(Agn::eddington_ratio(1e45, 1e8) > 0, 'the process goes on after an error');

// The uncertain, budget, propagate and batch forms.
$u = Agn::eddington_ratio_u(new Measured(1e45, 1e44), new Measured(1e8, 1e7));
close($u->value, Agn::eddington_ratio(1e45, 1e8), 1e-12, 'u value');
ok($u->stdDev > 0.0 && $u->warning === null, 'u standard deviation');
$b = Agn::xray_bolometric_correction_budget(new Measured(1e45, 1e44));
close($b->total, hypot(hypot($b->fromInputs, $b->fromSettings), $b->scatter), 1e-9, 'budget total');
$p = Agn::xray_bolometric_correction_propagate(new Measured(1e45, 1e44), null);
$q = Agn::xray_bolometric_correction_u(new Measured(1e45, 1e44));
close($p->stdDev, $q->stdDev, 1e-9, 'propagate with one number');
$batch = Agn::eddington_ratio_batch([1e45, 2e45], [1e8, 2e8]);
close($batch[1], Agn::eddington_ratio(2e45, 2e8), 1e-12, 'batch element');
try {
    Agn::eddington_ratio_batch([1e45, -2e45], [1e8, 2e8]);
    ok(false, 'a batch with a bad element was accepted');
} catch (AgnException $e) {
    ok($e->index === 1 && $e->kind === ErrorKind::OutOfRange, 'index of the failed element');
}
$s = Settings::defaults();
$before = Agn::eddington_luminosity_erg_s(1e8, $s);
$s->set('hydrogen_mass_fraction', 0.5);
ok(Agn::eddington_luminosity_erg_s(1e8, $s) !== $before, 'a changed setting changes the result');
close(Agn::eddington_luminosity_erg_s(1e8), $before, 1e-15, 'the default settings are not changed');
finish('errors');
