"""Tests of Settings.describe and of the `_batch` functions."""
import array
import sys
import unittest
from pathlib import Path
from typing import Any, cast

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import pyrmathagn as agn
from pyrmathagn import Settings


class Describe(unittest.TestCase):
    def test_default_and_the_four_places(self):
        s = Settings()
        s.apply_yaml("agn:\n  radiative_efficiency: 0.2\n", file="a.yml")
        s.apply_environ({"RICEMATH_AGN_OUTFLOW_GEOMETRY_FACTOR": "4"})
        s.set("radio_loudness_frequency_ghz", 1.4)
        d = cast(Any, s.describe(as_dict=True))
        self.assertEqual((d["eddington_rate_efficiency"]["source"], d["eddington_rate_efficiency"]["where"]),
                         ("default", ""))
        self.assertEqual((d["radiative_efficiency"]["source"], d["radiative_efficiency"]["where"]),
                         ("file", "a.yml:2"))
        self.assertEqual(d["outflow_geometry_factor"]["source"], "environment variable")
        self.assertEqual(d["outflow_geometry_factor"]["where"], "RICEMATH_AGN_OUTFLOW_GEOMETRY_FACTOR")
        self.assertEqual(d["outflow_geometry_factor"]["value"], 4.0)
        self.assertEqual((d["radio_loudness_frequency_ghz"]["source"], d["radio_loudness_frequency_ghz"]["unit"]),
                         ("program", "GHz"))

    def test_fields_and_text(self):
        d = cast(Any, Settings().describe(as_dict=True))
        row = d["log_virial_factor_fwhm"]
        self.assertEqual((row["value"], row["std_dev"]), (0.05, 0.12))
        self.assertTrue(row["citation"])
        self.assertEqual(d["constants"]["value"], "codata2022_iau2015")
        text = cast(str, Settings().describe())
        self.assertEqual(len(text.splitlines()), len(d))
        self.assertIn("source: default", text)

    def test_env_text_line_and_copy(self):
        s = Settings()
        s.apply_env_text("# c\nRICEMATH_AGN_OUTFLOW_GEOMETRY_FACTOR=2\n", file="x.env")
        self.assertEqual(cast(Any, s.copy().describe(as_dict=True))["outflow_geometry_factor"]["where"], "x.env:2")


class Batch(unittest.TestCase):
    def test_same_bits_as_plain(self):
        lum, mass = [9e44, 2.7e46], [1e8, 2e9]
        got = agn.eddington_ratio_batch(lum, array.array("d", mass))
        self.assertIsInstance(got, array.array)
        self.assertEqual(list(got), list(map(agn.eddington_ratio, lum, mass)))

    def test_buffer_protocol_and_integers(self):
        view = memoryview(array.array("f", [1.0, 2.0]))
        got = agn.eddington_ratio_batch(view, array.array("i", [10 ** 8, 10 ** 9]))
        self.assertEqual(len(got), 2)

    def test_class_gives_ints(self):
        got = agn.nii_class_batch([-1.0, 0.5], [0.0, 1.0])
        self.assertEqual(got.typecode, "i")
        self.assertEqual(list(got), [int(agn.nii_class(-1.0, 0.0)), int(agn.nii_class(0.5, 1.0))])

    def test_empty_and_length_mismatch(self):
        self.assertEqual(len(agn.eddington_ratio_batch([], [])), 0)
        with self.assertRaises(ValueError):
            agn.eddington_ratio_batch([1.0], [1.0, 2.0])

    def test_element_error_has_index_and_partial(self):
        with self.assertRaises(agn.AgnError) as ctx:
            agn.single_epoch_log_mass_msun_batch(agn.Line.HBETA, [4000.0, -1.0], [1e44, 3e45])
        err: Any = ctx.exception
        self.assertEqual(err.index, 1)
        self.assertNotEqual(err.partial[0], err.partial[0] + 1)  # first is a number
        self.assertTrue(err.partial[1] != err.partial[1])  # NaN

    def test_settings_argument(self):
        s = Settings()
        s.set("electron_mean_molecular_weight", 1.17)
        a = agn.eddington_ratio_batch([9e44], [1e8], settings=s)
        self.assertEqual(a[0], agn.eddington_ratio(9e44, 1e8, settings=s))


if __name__ == "__main__":
    unittest.main()
