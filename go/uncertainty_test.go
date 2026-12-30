package agn

import (
	"errors"
	"math"
	"testing"
)

func TestUncertainForms(t *testing.T) {
	c, _ := ConstantCorrectionByKey("heckman04_oiii")
	r, err := BolometricLuminosityConstantErgSU(c, Measured{1e41, 1e40})
	if err != nil || math.Abs(r.StdDev/r.Value-0.1) > 1e-12 {
		t.Fatalf("u form: %v %v", r, err)
	}
	if _, err = BolometricLuminosityConstantErgSU(c, Measured{1e41, -1}); !errors.Is(err, ErrBadStdDev) {
		t.Errorf("negative sd: %v", err)
	}
	p, _ := PowerLawCorrectionByKey("netzer19_xray")
	if _, err = BolometricLuminosityPowerLawErgSPropagate(p, []float64{1e43}, []float64{1e42}, [][]float64{{1, 0.5}, {0.5, 1}}); !errors.Is(err, ErrBadCorrelation) {
		t.Errorf("wrong size: %v", err)
	}
	if _, err = BolometricLuminosityPowerLawErgSPropagate(p, []float64{1e43}, []float64{1e42}, [][]float64{{2}}); !errors.Is(err, ErrBadCorrelation) {
		t.Errorf("diagonal: %v", err)
	}
	full, err := BolometricLuminosityPowerLawErgSPropagate(p, []float64{1e43}, []float64{1e42}, [][]float64{{1}})
	plainU, _ := BolometricLuminosityPowerLawErgSU(p, Measured{1e43, 1e42})
	if err != nil || full.Output != plainU {
		t.Errorf("correlation identity: %v %v", full.Output, plainU)
	}
	// near limit note
	near, _ := BolometricLuminosityConstantErgSU(c, Measured{1e41, 1e41})
	if near.Warning == nil || near.Warning.String() != "near_limit: luminosity_erg_s" {
		t.Errorf("note: %v", near.Warning)
	}
}
