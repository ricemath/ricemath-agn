package agn

import "math"

// LineVelocities are the percentile velocities of a line profile and the values derived from them.
type LineVelocities struct {
	V05KmS, V10KmS, V50KmS, V90KmS, V95KmS float64
	W80KmS, W90KmS, OffsetKmS, Asymmetry   float64
}

// Field is one output of a profile form: a value with a standard deviation, or the reason it is not available.
type Field struct {
	Uncertain
	Unavailable string // empty when the value is available
}

// LineVelocitiesU holds each output of LineVelocities with its standard deviation.
type LineVelocitiesU struct {
	V05KmS, V10KmS, V50KmS, V90KmS, V95KmS Field
	W80KmS, W90KmS, OffsetKmS, Asymmetry   Field
}

// GaussianComponent is one component of a sum of Gaussians: flux, centre and sigma.
type GaussianComponent struct{ Flux, VelocityKmS, SigmaKmS float64 }

// GaussianComponentU is a GaussianComponent with standard deviations.
type GaussianComponentU struct{ Flux, VelocityKmS, SigmaKmS Measured }

var pct = [5]float64{1.0 / 20.0, 1.0 / 10.0, 1.0 / 2.0, 9.0 / 10.0, 19.0 / 20.0}

func derived(v [5]float64) LineVelocities {
	w80 := v[3] - v[1]
	return LineVelocities{V05KmS: v[0], V10KmS: v[1], V50KmS: v[2], V90KmS: v[3], V95KmS: v[4], W80KmS: w80,
		W90KmS: v[4] - v[0], OffsetKmS: (v[0] + v[4]) / 2, Asymmetry: ((v[3] - v[2]) - (v[2] - v[1])) / w80}
}

func lineCoefficients(v LineVelocities) [9][5]float64 {
	w, a := v.W80KmS, v.Asymmetry
	return [9][5]float64{{1, 0, 0, 0, 0}, {0, 1, 0, 0, 0}, {0, 0, 1, 0, 0}, {0, 0, 0, 1, 0}, {0, 0, 0, 0, 1},
		{0, -1, 0, 1, 0}, {-1, 0, 0, 0, 1}, {0.5, 0, 0, 0, 0.5}, {0, (1 + a) / w, -2 / w, (1 - a) / w, 0}}
}

func finishU(v [5]float64, cov *[5][5]float64, ok [5]bool) LineVelocitiesU {
	d := derived(v)
	co := lineCoefficients(d)
	vals := [9]float64{d.V05KmS, d.V10KmS, d.V50KmS, d.V90KmS, d.V95KmS, d.W80KmS, d.W90KmS, d.OffsetKmS, d.Asymmetry}
	field := func(o int) Field {
		variance := 0.0
		for a := 0; a < 5; a++ {
			if co[o][a] != 0 && !ok[a] {
				return Field{Unavailable: "the line flux is 0 at a percentile velocity: no finite derivative"}
			}
			for b := 0; b < 5; b++ {
				variance += co[o][a] * co[o][b] * cov[a][b]
			}
		}
		return Field{Uncertain: Uncertain{Value: vals[o], StdDev: math.Sqrt(math.Max(variance, 0))}}
	}
	return LineVelocitiesU{field(0), field(1), field(2), field(3), field(4), field(5), field(6), field(7), field(8)}
}

func addOuter(cov *[5][5]float64, dv [5]float64, sd float64) {
	for a := 0; a < 5; a++ {
		for b := 0; b < 5; b++ {
			cov[a][b] += dv[a] * dv[b] * sd * sd
		}
	}
}

type loc struct {
	i       int
	t, flux float64
	v       float64
}

func checkProfile(velocity, flux []float64) (float64, error) {
	n := len(flux)
	if n < 2 || len(velocity) != n {
		return 0, badArg("velocity_km_s")
	}
	total := 0.0
	for k := 0; k < n; k++ {
		if math.IsNaN(velocity[k]) || math.IsInf(velocity[k], 0) || (k > 0 && velocity[k] <= velocity[k-1]) {
			return 0, badArg("velocity_km_s")
		}
		if math.IsNaN(flux[k]) || math.IsInf(flux[k], 0) || flux[k] < 0 {
			return 0, badArg("flux")
		}
		if k > 0 {
			total += 0.5 * (velocity[k] - velocity[k-1]) * (flux[k-1] + flux[k])
		}
	}
	if math.IsInf(total, 0) || math.IsNaN(total) || !(total > 0) {
		return 0, badArg("flux")
	}
	return total, nil
}

func locate(velocity, flux []float64, total float64) [5]loc {
	n := len(flux)
	last := n - 2
	end := loc{i: last, t: velocity[n-1] - velocity[last], flux: flux[n-1], v: velocity[n-1]}
	locs := [5]loc{end, end, end, end, end}
	cum, k := 0.0, 0
	for i := 0; i <= last; i++ {
		h := velocity[i+1] - velocity[i]
		g0, g1 := flux[i], flux[i+1]
		d := 0.5 * h * (g0 + g1)
		for k < 5 && cum+d >= pct[k]*total {
			r := math.Min(math.Max(pct[k]*total-cum, 0), d)
			a := (g1 - g0) / (2 * h)
			den := g0 + math.Sqrt(math.Max(g0*g0+4*a*r, 0))
			t := 0.0
			if r > 0 && den > 0 {
				t = math.Min(2*r/den, h)
			}
			locs[k] = loc{i: i, t: t, flux: g0 + (g1-g0)*t/h, v: velocity[i] + t}
			k++
		}
		cum += d
	}
	return locs
}

// ProfileVelocities gives the 5, 10, 50, 90 and 95 percent velocities of the cumulative flux of a profile.
func ProfileVelocities(velocityKmS, flux []float64) (LineVelocities, error) {
	total, err := checkProfile(velocityKmS, flux)
	if err != nil {
		return LineVelocities{}, err
	}
	l := locate(velocityKmS, flux, total)
	return checkedVelocities(derived([5]float64{l[0].v, l[1].v, l[2].v, l[3].v, l[4].v}))
}

// ProfileVelocitiesU is ProfileVelocities with a standard deviation of each flux value.
func ProfileVelocitiesU(velocityKmS []float64, flux []Measured) (LineVelocitiesU, error) {
	n := len(flux)
	if n != len(velocityKmS) || n < 2 {
		return LineVelocitiesU{}, badArg("velocity_km_s")
	}
	values := make([]float64, n)
	for k, m := range flux {
		if !(m.StdDev >= 0) || math.IsInf(m.StdDev, 0) {
			return LineVelocitiesU{}, &Error{Kind: KindBadStdDev, Argument: "flux"}
		}
		values[k] = m.Value
	}
	total, err := checkProfile(velocityKmS, values)
	if err != nil {
		return LineVelocitiesU{}, err
	}
	l := locate(velocityKmS, values, total)
	h := func(k int) float64 {
		if k+1 < n {
			return velocityKmS[k+1] - velocityKmS[k]
		}
		return 0
	}
	hp := func(k int) float64 {
		if k > 0 {
			return velocityKmS[k] - velocityKmS[k-1]
		}
		return 0
	}
	var cov [5][5]float64
	for k := 0; k < n; k++ {
		dEnd := (hp(k) + h(k)) / 2
		var dv [5]float64
		for a, lc := range l {
			if lc.flux <= 0 {
				continue
			}
			hi := velocityKmS[lc.i+1] - velocityKmS[lc.i]
			var dCum float64
			switch {
			case k < lc.i:
				dCum = (hp(k) + h(k)) / 2
			case k == lc.i:
				dCum = 0.5*hp(k) + lc.t - lc.t*lc.t/(2*hi)
			case k == lc.i+1:
				dCum = lc.t * lc.t / (2 * hi)
			}
			dv[a] = (pct[a]*dEnd - dCum) / lc.flux
		}
		addOuter(&cov, dv, flux[k].StdDev)
	}
	ok := [5]bool{l[0].flux > 0, l[1].flux > 0, l[2].flux > 0, l[3].flux > 0, l[4].flux > 0}
	return finishU([5]float64{l[0].v, l[1].v, l[2].v, l[3].v, l[4].v}, &cov, ok), nil
}

func normCdf(z float64) float64 { return 0.5 * math.Erfc(-z*math.Sqrt2/2) }
func normPdf(z float64) float64 { return math.Exp(-0.5*z*z) / math.Sqrt(2*math.Pi) }

func probit(p float64) float64 {
	lo, hi := -40.0, 40.0
	for i := 0; i < 200; i++ {
		mid := (lo + hi) / 2
		if normCdf(mid) < p {
			lo = mid
		} else {
			hi = mid
		}
	}
	return (lo + hi) / 2
}

func checkComponents(c []GaussianComponent) error {
	if len(c) == 0 {
		return badArg("components")
	}
	for _, x := range c {
		if math.IsNaN(x.Flux) || math.IsInf(x.Flux, 0) || !(x.Flux > 0) {
			return badArg("flux")
		}
		if math.IsNaN(x.VelocityKmS) || math.IsInf(x.VelocityKmS, 0) {
			return badArg("velocity_km_s")
		}
		if math.IsNaN(x.SigmaKmS) || math.IsInf(x.SigmaKmS, 0) || !(x.SigmaKmS > 0) {
			return badArg("sigma_km_s")
		}
	}
	return nil
}

const epsilon = 2.220446049250313e-16 // 2^-52, the spacing of float64 at 1

func gaussRoot(c []GaussianComponent, p float64) float64 {
	z := probit(p)
	lo, hi := math.Inf(1), math.Inf(-1)
	total := 0.0
	for _, x := range c {
		lo = math.Min(lo, x.VelocityKmS+z*x.SigmaKmS)
		hi = math.Max(hi, x.VelocityKmS+z*x.SigmaKmS)
		total += x.Flux
	}
	g := func(v float64) (float64, float64) {
		val, der := -p*total, 0.0
		for _, x := range c {
			zi := (v - x.VelocityKmS) / x.SigmaKmS
			val += x.Flux * normCdf(zi)
			der += x.Flux * normPdf(zi) / x.SigmaKmS
		}
		return val, der
	}
	v := (lo + hi) / 2
	for i := 0; i < 200; i++ {
		val, der := g(v)
		if val == 0 {
			return v
		}
		if val < 0 {
			lo = v
		} else {
			hi = v
		}
		newton := v - val/der
		next := (lo + hi) / 2
		if der > 0 && newton > lo && newton < hi {
			next = newton
		}
		done := math.Abs(next-v) <= 4*epsilon*math.Abs(next)
		v = next
		if done || hi-lo <= 2*epsilon*math.Abs(v) {
			break
		}
	}
	return v
}

// GaussianSumVelocities gives the percentile velocities of a sum of Gaussian components.
func GaussianSumVelocities(components []GaussianComponent) (LineVelocities, error) {
	if err := checkComponents(components); err != nil {
		return LineVelocities{}, err
	}
	var v [5]float64
	for i, p := range pct {
		v[i] = gaussRoot(components, p)
	}
	return checkedVelocities(derived(v))
}

// GaussianSumVelocitiesU is GaussianSumVelocities with a standard deviation of each component value.
func GaussianSumVelocitiesU(components []GaussianComponentU) (LineVelocitiesU, error) {
	plainC := make([]GaussianComponent, len(components))
	for i, c := range components {
		plainC[i] = GaussianComponent{c.Flux.Value, c.VelocityKmS.Value, c.SigmaKmS.Value}
	}
	if err := checkComponents(plainC); err != nil {
		return LineVelocitiesU{}, err
	}
	for _, c := range components {
		for _, m := range []Measured{c.Flux, c.VelocityKmS, c.SigmaKmS} {
			if !(m.StdDev >= 0) || math.IsInf(m.StdDev, 0) {
				return LineVelocitiesU{}, &Error{Kind: KindBadStdDev, Argument: "components"}
			}
		}
	}
	var v [5]float64
	for i, p := range pct {
		v[i] = gaussRoot(plainC, p)
	}
	var dgdv [5]float64
	for a := range dgdv {
		for _, x := range plainC {
			dgdv[a] += x.Flux * normPdf((v[a]-x.VelocityKmS)/x.SigmaKmS) / x.SigmaKmS
		}
	}
	var ok [5]bool
	for a := range ok {
		ok[a] = dgdv[a] > 0
	}
	var cov [5][5]float64
	for i, c := range components {
		x := plainC[i]
		var df, dmu, ds [5]float64
		for a := 0; a < 5; a++ {
			if !ok[a] {
				continue
			}
			z := (v[a] - x.VelocityKmS) / x.SigmaKmS
			w := x.Flux * normPdf(z) / x.SigmaKmS
			df[a] = -(normCdf(z) - pct[a]) / dgdv[a]
			dmu[a] = w / dgdv[a]
			ds[a] = w * z / dgdv[a]
		}
		addOuter(&cov, df, c.Flux.StdDev)
		addOuter(&cov, dmu, c.VelocityKmS.StdDev)
		addOuter(&cov, ds, c.SigmaKmS.StdDev)
	}
	return finishU(v, &cov, ok), nil
}

// checkedVelocities refuses overflow and collapsed percentile intervals.
func checkedVelocities(v LineVelocities) (LineVelocities, error) {
    for _, x := range [...]float64{v.V05KmS,v.V10KmS,v.V50KmS,v.V90KmS,v.V95KmS,v.W80KmS,v.W90KmS,v.OffsetKmS,v.Asymmetry} {
        if err := finite(x, "velocity_km_s"); err != nil { return LineVelocities{}, err }
    }
    return v,nil
}
