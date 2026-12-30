package agn

import "math"

func capped(name string, hi float64, open bool) limit {
	return limit{name: name, loOpen: open, hasHi: true, hi: hi}
}

// rels is the list of terms (setting, exponent): the derivative of the value over m is value * e / m.
func rels(value float64, items ...struct {
	m Value
	e float64
}) []setTerm {
	out := make([]setTerm, len(items))
	for i, it := range items {
		out[i] = relTerm(value, it.m, it.e)
	}
	return out
}

type me = struct {
	m Value
	e float64
}

func (s Settings) c(name string) Value { return s.constant(name) }

func rateValue(s Settings, power float64, eff Value) float64 {
	cl := s.c("speed_of_light").V
	return power / ergPerJoule * s.c("julian_year").V / (eff.V * cl * cl * s.solarMass().V)
}

var (
	eddOpacity = form{[]limit{capped("hydrogen_mass_fraction", 1, false)}, "hydrogen_mass_fraction",
		func(s Settings) func([]float64) core {
			return func(v []float64) core {
				st, mu := s.c("thomson_cross_section"), s.c("atomic_mass_constant")
				k := 10 * st.V / (2 * mu.V)
				value := k * (1 + v[0])
				return core{value: value, grad: []float64{k}, sets: rels(value, me{st, 1}, me{mu, -1})}
			}
		}}
	eddRatio = form{[]limit{above0("luminosity_bol_erg_s"), above0("mass_msun")}, "luminosity_bol_erg_s",
		func(s Settings) func([]float64) core {
			return func(v []float64) core {
				a := coreA(s)([]float64{v[1]})
				value := v[0] / a.value
				sets := make([]setTerm, len(a.sets))
				for i, t := range a.sets {
					sets[i] = setTerm{t.sd, -value / a.value * t.d}
				}
				return core{value: value, grad: []float64{value / v[0], -value / v[1]}, sets: sets}
			}
		}}
	accretionRate = form{[]limit{above0("luminosity_bol_erg_s")}, "luminosity_bol_erg_s",
		func(s Settings) func([]float64) core {
			return func(v []float64) core {
				eta := s.numbers["radiative_efficiency"]
				value := rateValue(s, v[0], eta)
				return core{value: value, grad: []float64{value / v[0]}, sets: rels(value, me{eta, -1},
					me{s.c("speed_of_light"), -2}, me{s.c("julian_year"), 1}, me{s.c("gravitational_constant"), 1},
					me{s.c("solar_mass_parameter"), -1})}
			}
		}}
	eddAccretionRate = form{[]limit{above0("mass_msun")}, "mass_msun",
		func(s Settings) func([]float64) core {
			return func(v []float64) core {
				kappa := s.numbers["eddington_rate_efficiency"]
				value := rateValue(s, coreA(s)(v).value, kappa)
				return core{value: value, grad: []float64{value / v[0]}, sets: rels(value, me{kappa, -1},
					me{s.c("speed_of_light"), -1}, me{s.c("julian_year"), 1}, me{s.c("gravitational_constant"), 1},
					me{s.c("proton_mass"), 1}, me{s.mu(), 1}, me{s.c("thomson_cross_section"), -1})}
			}
		}}
	salpeter = form{[]limit{above0("eddington_ratio")}, "eddington_ratio",
		func(s Settings) func([]float64) core {
			return func(v []float64) core {
				t0, d := tau0(s)
				value := t0 / v[0]
				return core{value: value, grad: []float64{-value / v[0]}, sets: scaleTerms(d, value)}
			}
		}}
	massGrowth = form{[]limit{above0("mass_msun"), above0("eddington_ratio"), from0("time_yr")}, "mass_msun",
		func(s Settings) func([]float64) core {
			return func(v []float64) core {
				t0, d := tau0(s)
				q := v[2] * v[1] / t0
				growth := math.Exp(q)
				value := v[0] * growth
				return core{value: value, grad: []float64{growth, value * v[2] / t0, value * v[1] / t0},
					sets: scaleTerms(d, -value*q)}
			}
		}}
	thinDisc = form{[]limit{above0("luminosity_opt_erg_s"), above0("mass_msun"), capped("cos_inclination", 1, true)},
		"luminosity_opt_erg_s", func(s Settings) func([]float64) core { return thinCore(s.coefs["thin_disc_rate"]) }}
	thinDimless = form{[]limit{above0("luminosity_5100_erg_s"), above0("mass_msun"), capped("cos_inclination", 1, true)},
		"luminosity_5100_erg_s", func(s Settings) func([]float64) core {
			return thinCore(s.coefs["thin_disc_dimensionless_rate"])
		}}
)

func scaleTerms(d []setTerm, k float64) []setTerm {
	out := make([]setTerm, len(d))
	for i, t := range d {
		out[i] = setTerm{t.sd, k * t.d}
	}
	return out
}

// tau0 is the Salpeter time scale and the derivative of its logarithm over each setting.
func tau0(s Settings) (float64, []setTerm) {
	st, cl, g, mp, yr := s.c("thomson_cross_section"), s.c("speed_of_light"), s.c("gravitational_constant"),
		s.c("proton_mass"), s.c("julian_year")
	eta, mu := s.numbers["radiative_efficiency"], s.mu()
	e := eta.V
	value := e / (1 - e) * st.V * cl.V / (pi4 * g.V * mp.V * mu.V * yr.V)
	return value, []setTerm{{eta.SD, 1 / (e * (1 - e))}, {st.SD, 1 / st.V}, {cl.SD, 1 / cl.V}, {g.SD, -1 / g.V},
		{mp.SD, -1 / mp.V}, {mu.SD, -1 / mu.V}, {yr.SD, -1 / yr.V}}
}

func thinCore(r map[string]Value) func([]float64) core {
	return func(v []float64) core {
		c, a, b, l0, m0 := r["coefficient"], r["luminosity_exponent"], r["mass_exponent"], r["reference_luminosity"], r["reference_mass"]
		x := v[0] / l0.V / v[2]
		y := v[1] / m0.V
		value := c.V * math.Pow(x, a.V) * math.Pow(y, b.V)
		return core{value: value, grad: []float64{a.V * value / v[0], b.V * value / v[1], -a.V * value / v[2]},
			sets: []setTerm{{c.SD, value / c.V}, {a.SD, value * math.Log(x)}, {b.SD, value * math.Log(y)},
				{l0.SD, -a.V * value / l0.V}, {m0.SD, -b.V * value / m0.V}}}
	}
}

// ElectronScatteringOpacityCm2G gives the opacity 10 sigma_T (1 + X) / (2 m_u) in cm^2/g.
func ElectronScatteringOpacityCm2G(s Settings, hydrogenMassFraction float64) (float64, error) {
	return eddOpacity.plain(s, hydrogenMassFraction)
}

// ElectronScatteringOpacityCm2GPropagate is the low-level form: correlation (nil for none) and the gradient.
func ElectronScatteringOpacityCm2GPropagate(s Settings, v, u []float64, r [][]float64) (Propagated, error) {
	return eddOpacity.propagate(s, v, u, r)
}

// ElectronScatteringOpacityCm2GU is the form with standard deviations of the input and the constants.
func ElectronScatteringOpacityCm2GU(s Settings, hydrogenMassFraction Measured) (Uncertain, error) {
	return eddOpacity.u(s, hydrogenMassFraction)
}

// EddingtonRatio gives the bolometric luminosity over the Eddington luminosity.
func EddingtonRatio(s Settings, luminosityBolErgS, massMsun float64) (float64, error) {
	return eddRatio.plain(s, luminosityBolErgS, massMsun)
}

// EddingtonRatioPropagate is the low-level form.
func EddingtonRatioPropagate(s Settings, v, u []float64, r [][]float64) (Propagated, error) {
	return eddRatio.propagate(s, v, u, r)
}

// EddingtonRatioU is the form with standard deviations.
func EddingtonRatioU(s Settings, luminosityBolErgS, massMsun Measured) (Uncertain, error) {
	return eddRatio.u(s, luminosityBolErgS, massMsun)
}

// AccretionRateMsunYr gives the accretion rate L / (eta c^2) in solar masses per year.
func AccretionRateMsunYr(s Settings, luminosityBolErgS float64) (float64, error) {
	return accretionRate.plain(s, luminosityBolErgS)
}

// AccretionRateMsunYrPropagate is the low-level form.
func AccretionRateMsunYrPropagate(s Settings, v, u []float64, r [][]float64) (Propagated, error) {
	return accretionRate.propagate(s, v, u, r)
}

// AccretionRateMsunYrU is the form with standard deviations.
func AccretionRateMsunYrU(s Settings, luminosityBolErgS Measured) (Uncertain, error) {
	return accretionRate.u(s, luminosityBolErgS)
}

// EddingtonAccretionRateMsunYr gives the accretion rate at the Eddington luminosity.
func EddingtonAccretionRateMsunYr(s Settings, massMsun float64) (float64, error) {
	return eddAccretionRate.plain(s, massMsun)
}

// EddingtonAccretionRateMsunYrPropagate is the low-level form.
func EddingtonAccretionRateMsunYrPropagate(s Settings, v, u []float64, r [][]float64) (Propagated, error) {
	return eddAccretionRate.propagate(s, v, u, r)
}

// EddingtonAccretionRateMsunYrU is the form with standard deviations.
func EddingtonAccretionRateMsunYrU(s Settings, massMsun Measured) (Uncertain, error) {
	return eddAccretionRate.u(s, massMsun)
}

// SalpeterTimeYr gives the e-folding time of the mass in years.
func SalpeterTimeYr(s Settings, eddingtonRatio float64) (float64, error) {
	return salpeter.plain(s, eddingtonRatio)
}

// SalpeterTimeYrPropagate is the low-level form.
func SalpeterTimeYrPropagate(s Settings, v, u []float64, r [][]float64) (Propagated, error) {
	return salpeter.propagate(s, v, u, r)
}

// SalpeterTimeYrU is the form with standard deviations.
func SalpeterTimeYrU(s Settings, eddingtonRatio Measured) (Uncertain, error) {
	return salpeter.u(s, eddingtonRatio)
}

// MassAfterGrowthMsun gives the mass after a time at a constant Eddington ratio.
func MassAfterGrowthMsun(s Settings, massMsun, eddingtonRatio, timeYr float64) (float64, error) {
	return massGrowth.plain(s, massMsun, eddingtonRatio, timeYr)
}

// MassAfterGrowthMsunPropagate is the low-level form.
func MassAfterGrowthMsunPropagate(s Settings, v, u []float64, r [][]float64) (Propagated, error) {
	return massGrowth.propagate(s, v, u, r)
}

// MassAfterGrowthMsunU is the form with standard deviations.
func MassAfterGrowthMsunU(s Settings, massMsun, eddingtonRatio, timeYr Measured) (Uncertain, error) {
	return massGrowth.u(s, massMsun, eddingtonRatio, timeYr)
}

// AccretionRateThinDiscMsunYr gives the thin disc accretion rate from the optical luminosity.
func AccretionRateThinDiscMsunYr(s Settings, luminosityOptErgS, massMsun, cosInclination float64) (float64, error) {
	return thinDisc.plain(s, luminosityOptErgS, massMsun, cosInclination)
}

// AccretionRateThinDiscMsunYrPropagate is the low-level form.
func AccretionRateThinDiscMsunYrPropagate(s Settings, v, u []float64, r [][]float64) (Propagated, error) {
	return thinDisc.propagate(s, v, u, r)
}

// AccretionRateThinDiscMsunYrU is the form with standard deviations.
func AccretionRateThinDiscMsunYrU(s Settings, luminosityOptErgS, massMsun, cosInclination Measured) (Uncertain, error) {
	return thinDisc.u(s, luminosityOptErgS, massMsun, cosInclination)
}

// DimensionlessAccretionRateThinDisc gives the dimensionless thin disc accretion rate.
func DimensionlessAccretionRateThinDisc(s Settings, luminosity5100ErgS, massMsun, cosInclination float64) (float64, error) {
	return thinDimless.plain(s, luminosity5100ErgS, massMsun, cosInclination)
}

// DimensionlessAccretionRateThinDiscPropagate is the low-level form.
func DimensionlessAccretionRateThinDiscPropagate(s Settings, v, u []float64, r [][]float64) (Propagated, error) {
	return thinDimless.propagate(s, v, u, r)
}

// DimensionlessAccretionRateThinDiscU is the form with standard deviations.
func DimensionlessAccretionRateThinDiscU(s Settings, luminosity5100ErgS, massMsun, cosInclination Measured) (Uncertain, error) {
	return thinDimless.u(s, luminosity5100ErgS, massMsun, cosInclination)
}
