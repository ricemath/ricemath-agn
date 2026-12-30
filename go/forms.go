package agn

import "math"

// uForm builds a _u result from a _propagate function: no correlation, the standard deviations of the inputs.
func uForm(prop func(values, stdDevs []float64, correlation [][]float64) (Propagated, error), in ...Measured) (Uncertain, error) {
	v := make([]float64, len(in))
	u := make([]float64, len(in))
	for i, m := range in {
		v[i], u[i] = m.Value, m.StdDev
	}
	p, err := prop(v, u, nil)
	return p.Output, err
}

// checkSize returns the error of a call with a wrong number of values or standard deviations.
func checkSize(values, stdDevs []float64, names ...string) error {
	if len(values) != len(names) {
		return &Error{Kind: KindOutOfRange, Argument: "values"}
	}
	if len(stdDevs) != len(names) {
		return &Error{Kind: KindBadStdDev, Argument: "std_devs"}
	}
	return nil
}

// propOf checks the sizes and propagates.
func propOf(limits []limit, calibration [][2]float64, values, stdDevs []float64, correlation [][]float64,
	f func([]float64) core, out string) (Propagated, error) {
	names := make([]string, len(limits))
	for i, l := range limits {
		names[i] = l.name
	}
	if err := checkSize(values, stdDevs, names...); err != nil {
		return Propagated{}, err
	}
	return propagate(limits, calibration, values, stdDevs, correlation, f, out)
}

func anyFinite(name string) limit { return limit{name: name, anyReal: true} }
func from0(name string) limit     { return limit{name: name} }

// coreLogLin is the log-linear relation y0 + intercept + slope (x - x0) of a calibration set.
func coreLogLin(c map[string]Value) func([]float64) core {
	return func(v []float64) core {
		b, m, x0, y0 := c["intercept"], c["slope"], c["log_reference_x"], c["log_reference_y"]
		dx := v[0] - x0.V
		return core{value: y0.V + b.V + m.V*dx, grad: []float64{m.V}, sets: []setTerm{
			{b.SD, 1}, {m.SD, dx}, {x0.SD, -m.V}, {y0.SD, 1}}}
	}
}

func finiteSet(c map[string]Value, keys ...string) bool {
	for _, k := range keys {
		v, ok := c[k]
		if !ok || math.IsNaN(v.V) || math.IsInf(v.V, 0) || !(v.SD >= 0) || math.IsInf(v.SD, 0) {
			return false
		}
	}
	return true
}

func logLinValid(c map[string]Value) bool {
	return finiteSet(c, "intercept", "slope", "log_reference_x", "log_reference_y")
}
