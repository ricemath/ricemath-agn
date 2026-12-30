package agn

import (
	"errors"
	"math"
	"testing"
)

func argOf(t *testing.T, err error) string {
	t.Helper()
	var e *Error
	if !errors.As(err, &e) || e.Kind != KindOutOfRange {
		t.Fatalf("want out of range error, got %v", err)
	}
	return e.Argument
}

// The 1/Va sum of volumes 2 and 4 is 0.75 per unit width; the Poisson sd is sqrt(1/4 + 1/16).
func TestOneOverVaAndBinned(t *testing.T) {
	r, err := OneOverVaDensity([]float64{2, 4}, 1)
	if err != nil || math.Abs(r.Value-0.75) > 1e-15 || math.Abs(r.StdDev-math.Sqrt(0.3125)) > 1e-15 {
		t.Fatalf("1/Va: %v %v", r, err)
	}
	b, err := BinnedDensity(6, []float64{0, 1, 3}, []float64{2, 2, 2})
	if err != nil || math.Abs(b.Value-1) > 1e-15 || math.Abs(b.StdDev-math.Sqrt(6)/6) > 1e-15 {
		t.Fatalf("binned: %v %v", b, err)
	}
	bad := map[string]error{}
	_, bad["accessible_volumes_mpc3"] = OneOverVaDensity(nil, 1)
	_, bad["bin_width"] = OneOverVaDensity([]float64{1}, 0)
	_, bad["count"] = BinnedDensity(0, []float64{0, 1}, []float64{1, 1})
	_, bad["nodes"] = BinnedDensity(1, []float64{1, 0}, []float64{1, 1})
	_, bad["flux_density_ch2"] = IracAgnSelected(DefaultSettings(), 1, -2, 4, 10)
	for want, err := range bad {
		if got := argOf(t, err); got != want {
			t.Errorf("want %s got %s", want, got)
		}
	}
}

func TestIracWedge(t *testing.T) {
	s := DefaultSettings()
	if in, err := IracAgnSelected(s, 1, 2, 4, 10); err != nil || !in {
		t.Errorf("inside: %v %v", in, err)
	}
	if out, err := IracAgnSelected(s, 1, 1, 1, 1); err != nil || out {
		t.Errorf("outside: %v %v", out, err)
	}
}

type rangeCase struct {
	name string
	err  error
	arg  string
}

// checkOutOfRange expects each case to fail with an out of range error naming its argument.
func checkOutOfRange(t *testing.T, cases []rangeCase) {
	t.Helper()
	for _, c := range cases {
		var e *Error
		if !errors.As(c.err, &e) || e.Kind != KindOutOfRange || e.Argument != c.arg {
			t.Errorf("%s: got %v want out of range for %s", c.name, c.err, c.arg)
		}
	}
}
