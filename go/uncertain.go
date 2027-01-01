package agn

import "math"

// Measured is a number with a standard deviation.
type Measured struct{ Value, StdDev float64 }

// WarningKind is the kind of a Warning.
type WarningKind string

// The kinds of warning.
const (
	NearLimit          WarningKind = "near_limit"
	OutsideCalibration WarningKind = "outside_calibration"
)

// Warning names the input that caused it.
type Warning struct {
	Kind  WarningKind
	Input string
}

// String gives "kind: input", as the Rust Display does.
func (w Warning) String() string { return string(w.Kind) + ": " + w.Input }

// Uncertain is a value with its standard deviation and an optional note (warning).
type Uncertain struct {
	Value, StdDev float64
	Warning       *Warning
}

// Propagated is the low-level result: the output and the gradient over the inputs.
type Propagated struct {
	Output   Uncertain
	Gradient []float64

	varInputs, varSettings float64 // the two parts of the variance, for the budget forms
}

const (
	tolTight = 1e-12
	tolLoose = 1e-9
)

// limit is the range of one input: above 0 (open) or from 0.
type limit struct {
	name    string
	loOpen  bool
	anyReal bool
	hasHi   bool
	hi      float64
}

func above0(name string) limit { return limit{name: name, loOpen: true} }

func (l limit) holds(x float64) bool {
	if math.IsNaN(x) || math.IsInf(x, 0) {
		return false
	}
	if l.hasHi && x > l.hi {
		return false
	}
	switch {
	case l.anyReal:
		return true
	case l.loOpen:
		return x > 0
	}
	return x >= 0
}

// setTerm is the standard deviation of a coefficient and the derivative of the value over it.
type setTerm struct{ sd, d float64 }

// core is the value, the gradient and the coefficient terms of one function.
type core struct {
	value float64
	grad  []float64
	sets  []setTerm
}

func checkLimits(limits []limit, v []float64) error {
	for i, l := range limits {
		if !l.holds(v[i]) {
			return &Error{Kind: KindOutOfRange, Argument: l.name}
		}
	}
	return nil
}

func finite(value float64, argument string) error {
	if math.IsNaN(value) || math.IsInf(value, 0) {
		return &Error{Kind: KindNotFinite, Argument: argument}
	}
	return nil
}

// plain checks the limits and gives the value.
func plain(limits []limit, v []float64, f func([]float64) core, out string) (float64, error) {
	if err := checkLimits(limits, v); err != nil {
		return math.NaN(), err
	}
	c := f(v)
	if err := finite(c.value, out); err != nil {
		return math.NaN(), err
	}
	return c.value, nil
}

// checkCorrelation applies the rules of spec/uncertainty.md: unit diagonal, symmetric, positive semidefinite.
func checkCorrelation(r [][]float64, n int) error {
	bad := func(reason string) error { return &Error{Kind: KindBadCorrelation, Argument: reason} }
	if len(r) != n {
		return bad("has the wrong size")
	}
	for i := range r {
		if len(r[i]) != n {
			return bad("has the wrong size")
		}
	}
	for i := 0; i < n; i++ {
		if math.Abs(r[i][i]-1) > tolTight {
			return bad("has a diagonal other than 1")
		}
		for j := 0; j < i; j++ {
			if math.IsNaN(r[i][j]) || math.IsInf(r[i][j], 0) || math.Abs(r[i][j]-r[j][i]) > tolTight {
				return bad("is not symmetric")
			}
		}
	}
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := 0; j < n; j++ {
		d := r[j][j]
		for k := 0; k < j; k++ {
			d -= l[j][k] * l[j][k]
		}
		if d < -tolLoose {
			return bad("is not positive semidefinite")
		}
		piv := 0.0
		if d > tolTight {
			piv = math.Sqrt(d)
		}
		l[j][j] = piv
		for i := j + 1; i < n; i++ {
			s := r[i][j]
			for k := 0; k < j; k++ {
				s -= l[i][k] * l[j][k]
			}
			if piv > 0 {
				l[i][j] = s / piv
			} else if math.Abs(s) > tolLoose {
				return bad("is not positive semidefinite")
			}
		}
	}
	return nil
}

// propagate is the shared code of the _u and _propagate forms. The variance is the quadratic form
// of the gradient with the correlation, plus the variance of the coefficients (uncorrelated).
// calibration[i] is the range of log10 of input i where the set was fitted; nil means no range.
func propagate(limits []limit, calibration [][2]float64, values, stdDevs []float64, correlation [][]float64,
	f func([]float64) core, out string) (Propagated, error) {
	n := len(limits)
	for i, u := range stdDevs {
		if !(u >= 0) || math.IsInf(u, 0) {
			return Propagated{}, &Error{Kind: KindBadStdDev, Argument: limits[i].name}
		}
	}
	if correlation != nil {
		if err := checkCorrelation(correlation, n); err != nil {
			return Propagated{}, err
		}
	}
	if err := checkLimits(limits, values); err != nil {
		return Propagated{}, err
	}
	c := f(values)
	if err := finite(c.value, out); err != nil {
		return Propagated{}, err
	}
	varInputs := 0.0
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			r := 0.0
			switch {
			case correlation != nil:
				r = correlation[i][j]
			case i == j:
				r = 1
			}
			varInputs += c.grad[i] * c.grad[j] * stdDevs[i] * stdDevs[j] * r
		}
	}
	varInputs = math.Max(varInputs, 0)
	varSettings := 0.0
	for _, t := range c.sets {
		varSettings += (t.d * t.sd) * (t.d * t.sd)
	}
	var warning *Warning
	for i, l := range limits {
		x, u := values[i], stdDevs[i]
		below := !l.anyReal && ((l.loOpen && x-2*u <= 0) || (!l.loOpen && x-2*u < 0))
		if u > 0 && (below || (l.hasHi && x+2*u > l.hi)) {
			warning = &Warning{Kind: NearLimit, Input: l.name}
			break
		}
	}
	if warning == nil && calibration != nil {
		for i, l := range limits {
			lx := math.Log10(values[i])
			if lx < calibration[i][0] || lx > calibration[i][1] {
				warning = &Warning{Kind: OutsideCalibration, Input: l.name}
				break
			}
		}
	}
	sd := math.Sqrt(varInputs + varSettings)
	if err := finite(sd, out); err != nil {
		return Propagated{}, err
	}
	return Propagated{Output: Uncertain{Value: c.value, StdDev: sd, Warning: warning}, Gradient: c.grad,
		varInputs: varInputs, varSettings: varSettings}, nil
}
