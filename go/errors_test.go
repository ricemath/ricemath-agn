package agn

import (
	"errors"
	"math"
	"testing"
)

func TestInvalidInputs(t *testing.T) {
	c, _ := ConstantCorrectionByKey("heckman04_oiii")
	p, _ := PowerLawCorrectionByKey("netzer19_5100")
	calls := map[string]func() error{
		"constant": func() error { _, err := BolometricLuminosityConstantErgS(c, -1); return err },
		"power":    func() error { _, err := BolometricLuminosityPowerLawErgS(p, math.NaN()); return err },
	}
	for name, call := range calls {
		err := call()
		var e *Error
		if !errors.Is(err, ErrOutOfRange) || !errors.As(err, &e) || e.Argument != "luminosity_erg_s" {
			t.Errorf("%s: got %v", name, err)
		}
	}
	if _, err := BolometricLuminosityConstantErgS(ConstantCorrection{}, 1); !errors.Is(err, &Error{KindOutOfRange, "set"}) {
		t.Errorf("bad set: %v", err)
	}
}

func TestInvalidInputsEddington(t *testing.T) {
	s := DefaultSettings()
	for name, call := range map[string]func() error{
		"luminosity": func() error { _, err := EddingtonLuminosityErgS(s, 0); return err },
		"opacity":    func() error { _, err := EddingtonLuminosityOpacityErgS(s, 1e8, -1); return err },
	} {
		var e *Error
		if err := call(); !errors.Is(err, ErrOutOfRange) || !errors.As(err, &e) || e.Argument == "" {
			t.Errorf("%s: %v", name, err)
		}
	}
	bad := DefaultSettings()
	bad.numbers["radiative_efficiency"] = Value{V: 2}
	if _, err := EddingtonLuminosityErgS(bad, 1e8); !errors.Is(err, &Error{KindOutOfRange, "settings"}) {
		t.Errorf("bad settings: %v", err)
	}
}
