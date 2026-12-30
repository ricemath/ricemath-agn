package agn

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-agn/go/internal/fixture"
)

func lineList(l LineVelocities) []float64 {
	return []float64{l.V05KmS, l.V10KmS, l.V50KmS, l.V90KmS, l.V95KmS}
}

// TestReplayProfileAndGauss replays the profile and gauss rows of tests/data/outflow.tsv (percentile velocities).
func TestReplayProfileAndGauss(t *testing.T) {
	rows, err := fixture.Rows("outflow")
	if err != nil {
		t.Fatal(err)
	}
	n := 0
	for _, f := range rows {
		if f[0] != "profile" && f[0] != "gauss" {
			continue
		}
		a, _ := fixture.Floats(f[2])
		want, _ := fixture.Floats(f[3])
		var got LineVelocities
		var u LineVelocitiesU
		var e1, e2 error
		if f[0] == "profile" {
			m := len(a) / 2
			flux := make([]Measured, m)
			for i := range flux {
				flux[i] = Measured{a[m+i], 0}
			}
			got, e1 = ProfileVelocities(a[:m], a[m:])
			u, e2 = ProfileVelocitiesU(a[:m], flux)
		} else {
			c := make([]GaussianComponent, len(a)/3)
			cu := make([]GaussianComponentU, len(c))
			for i := range c {
				c[i] = GaussianComponent{a[3*i], a[3*i+1], a[3*i+2]}
				cu[i] = GaussianComponentU{Measured{a[3*i], 0}, Measured{a[3*i+1], 0}, Measured{a[3*i+2], 0}}
			}
			got, e1 = GaussianSumVelocities(c)
			u, e2 = GaussianSumVelocitiesU(cu)
		}
		if e1 != nil || e2 != nil {
			t.Fatalf("%s: %v %v", f[1], e1, e2)
		}
		for i, g := range lineList(got) {
			if math.Abs(g-want[i]) > 1e-9*math.Max(1, math.Abs(want[i])) {
				t.Errorf("%s v[%d] %v want %v", f[1], i, g, want[i])
			}
		}
		if u.V50KmS.Unavailable != "" || u.V50KmS.Value != got.V50KmS || u.V50KmS.StdDev != 0 {
			t.Errorf("%s zero sd form: %+v", f[1], u.V50KmS)
		}
		n++
	}
	if n < 2 {
		t.Fatal("rows missing")
	}
}

func TestProfileAndGaussInvalid(t *testing.T) {
	check := func(err error, arg string) {
		t.Helper()
		var e *Error
		if !errors.As(err, &e) || e.Kind != KindOutOfRange || e.Argument != arg {
			t.Errorf("want out of range %s, got %v", arg, err)
		}
	}
	_, err := ProfileVelocities([]float64{0, 1}, []float64{1})
	check(err, "velocity_km_s")
	_, err = ProfileVelocities([]float64{0, 1}, []float64{1, -1})
	check(err, "flux")
	_, err = GaussianSumVelocities(nil)
	check(err, "components")
	_, err = GaussianSumVelocities([]GaussianComponent{{1, 0, 0}})
	check(err, "sigma_km_s")
	_, err = ProfileVelocitiesU([]float64{0, 1}, []Measured{{1, -1}, {1, 0}})
	if !errors.Is(err, ErrBadStdDev) {
		t.Errorf("bad sd: %v", err)
	}
	_, err = GaussianSumVelocitiesU([]GaussianComponentU{{Measured{1, 0}, Measured{0, math.NaN()}, Measured{1, 0}}})
	if !errors.Is(err, ErrBadStdDev) {
		t.Errorf("bad sd: %v", err)
	}
	// a Gaussian of sigma 100 has its 50 % velocity at the centre and a W80 of 2 * 1.2816 * 100
	g, _ := GaussianSumVelocities([]GaussianComponent{{1, 50, 100}})
	if math.Abs(g.V50KmS-50) > 1e-9 || math.Abs(g.W80KmS-2*1.2815515655446004*100) > 1e-6 {
		t.Errorf("single gaussian: %+v", g)
	}
}
