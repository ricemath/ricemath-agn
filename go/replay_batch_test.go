package agn

import (
	"errors"
	"math"
	"testing"
)

// TestBatchMatchesPlain checks that each element of a Batch call is the result of the plain function.
func TestBatchMatchesPlain(t *testing.T) {
	s := DefaultSettings()
	width, lum := []float64{4000, 2500, 8000}, []float64{1e44, 3e45, 2e43}
	mass := []float64{1e8, 2e9, 5e7}
	set, _ := RelationByKey("vp06_hbeta_fwhm_l5100")
	out := make([]float64, 3)
	cases := []struct {
		name  string
		run   func() error
		plain func(i int) (float64, error)
	}{
		{"virial", func() error { return VirialLogMassMsunBatch(set, width, lum, out) },
			func(i int) (float64, error) { return VirialLogMassMsun(set, width[i], lum[i]) }},
		{"single epoch", func() error { return SingleEpochLogMassMsunBatch(s, MgII, width, lum, out) },
			func(i int) (float64, error) { return SingleEpochLogMassMsun(s, MgII, width[i], lum[i]) }},
		{"eddington ratio", func() error { return EddingtonRatioBatch(s, lum, mass, out) },
			func(i int) (float64, error) { return EddingtonRatio(s, lum[i], mass[i]) }},
		{"continuum", func() error { return BolometricLuminosityContinuumErgSBatch(s, "5100", lum, out) },
			func(i int) (float64, error) { return BolometricLuminosityContinuumErgS(s, "5100", lum[i]) }},
		{"per dex", func() error { return DoublePowerLawPerDexBatch([]float64{44, 45, 46}, 45, 1e-5, 0.5, 2.5, out) },
			func(i int) (float64, error) { return DoublePowerLawPerDex(float64(44+i), 45, 1e-5, 0.5, 2.5) }},
		{"per mag", func() error { return DoublePowerLawPerMagBatch([]float64{-22, -24, -26}, -24, 1e-6, -1.5, -3.5, out) },
			func(i int) (float64, error) { return DoublePowerLawPerMag(float64(-22-2*i), -24, 1e-6, -1.5, -3.5) }},
		{"lf", func() error { return BolometricLfPerDexMpc3Batch(s, []float64{44, 45, 46}, []float64{0.5, 1, 2}, out) },
			func(i int) (float64, error) { return BolometricLfPerDexMpc3(s, float64(44+i), []float64{0.5, 1, 2}[i]) }},
	}
	for _, c := range cases {
		if err := c.run(); err != nil {
			t.Errorf("%s: %v", c.name, err)
			continue
		}
		for i := range out {
			want, err := c.plain(i)
			if err != nil || out[i] != want {
				t.Errorf("%s[%d]: %v want %v (%v)", c.name, i, out[i], want, err)
			}
		}
	}
}

// TestBatchErrors covers a wrong length (nothing is written) and the first failed element (NaN).
func TestBatchErrors(t *testing.T) {
	s := DefaultSettings()
	out := []float64{7, 7, 7}
	var be *BatchError
	err := EddingtonRatioBatch(s, []float64{1e45, 1e45}, []float64{1e8, 1e8, 1e8}, out)
	if !errors.As(err, &be) || be.Index != -1 || be.Argument != "luminosity_bol_erg_s" || out[0] != 7 {
		t.Errorf("length: %v, out %v", err, out)
	}
	err = EddingtonRatioBatch(s, []float64{1e45, -1, 0}, []float64{1e8, 1e8, 1e8}, out)
	if !errors.As(err, &be) || be.Index != 1 || !errors.Is(err, &Error{Kind: KindOutOfRange, Argument: "luminosity_bol_erg_s"}) {
		t.Fatalf("element: %v", err)
	}
	if math.IsNaN(out[0]) || !math.IsNaN(out[1]) || !math.IsNaN(out[2]) {
		t.Errorf("out %v", out)
	}
	if err := EddingtonRatioBatch(s, nil, nil, nil); err != nil {
		t.Errorf("empty: %v", err)
	}
}

// TestClassBatch checks the three diagram batches against the plain functions, and the Invalid class.
func TestClassBatch(t *testing.T) {
	s := DefaultSettings()
	x, y := []float64{-1, 0, math.NaN()}, []float64{0, 1.5, 0}
	for name, run := range map[string]struct {
		batch func([]EmissionLineClass) error
		plain func(i int) (EmissionLineClass, error)
	}{
		"nii": {func(o []EmissionLineClass) error { return NiiClassBatch(s, x, y, o) }, func(i int) (EmissionLineClass, error) { return NiiClass(s, x[i], y[i]) }},
		"sii": {func(o []EmissionLineClass) error { return SiiClassBatch(s, x, y, o) }, func(i int) (EmissionLineClass, error) { return SiiClass(s, x[i], y[i]) }},
		"oi":  {func(o []EmissionLineClass) error { return OiClassBatch(s, x, y, o) }, func(i int) (EmissionLineClass, error) { return OiClass(s, x[i], y[i]) }},
	} {
		out := make([]EmissionLineClass, 3)
		var be *BatchError
		if err := run.batch(out); !errors.As(err, &be) || be.Index != 2 {
			t.Errorf("%s: %v", name, err)
		}
		for i := 0; i < 2; i++ {
			if want, _ := run.plain(i); out[i] != want {
				t.Errorf("%s[%d]: %v want %v", name, i, out[i], want)
			}
		}
		if out[2] != Invalid {
			t.Errorf("%s: element with an error is %v", name, out[2])
		}
	}
}

// TestSettingsFractionValidate covers the two functions of the settings.
func TestSettingsFractionValidate(t *testing.T) {
	s := DefaultSettings()
	other := s.Clone()
	if err := other.SetFraction("constants.gravitational_constant", 1, 3); err != nil {
		t.Fatal(err)
	}
	if v, _ := other.Get("constants.gravitational_constant"); v.V != 1.0/3.0 || v.SD != 0 {
		t.Errorf("fraction set %v", v)
	}
	for _, c := range [][2]int64{{1, 0}, {1, -2}, {1 << 54, 1}, {1, 1 << 54}} {
		if err := other.SetFraction("constants.speed_of_light", c[0], c[1]); !errors.Is(err, &ConfigError{Kind: BadNumber}) {
			t.Errorf("fraction %v: %v", c, err)
		}
	}
	if err := other.SetFraction("no.such_key", 1, 2); !errors.Is(err, &ConfigError{Kind: UnknownKey}) {
		t.Errorf("unknown key: %v", err)
	}
	if err := s.Validate(); err != nil {
		t.Errorf("default: %v", err)
	}
	bad := s.Clone()
	bad.numbers["electron_mean_molecular_weight"] = Value{math.NaN(), 0}
	if err := bad.Validate(); !errors.Is(err, &ConfigError{Kind: OutOfRange}) {
		t.Errorf("nan: %v", err)
	}
	bad = s.Clone()
	v := bad.numbers["electron_mean_molecular_weight"]
	bad.numbers["electron_mean_molecular_weight"] = Value{v.V, -1}
	if err := bad.Validate(); !errors.Is(err, &ConfigError{Kind: NegativeStdDev}) {
		t.Errorf("negative sd: %v", err)
	}
}
