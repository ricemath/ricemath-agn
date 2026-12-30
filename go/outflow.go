package agn

import "math"

const (
	ergPerJouleO = 1e7 // exact: 1 W = 1e7 erg/s
	dynPerNewton = 1e5 // exact: 1 N = 1e5 dyn
)

// GasMassLine is the line of an ionised gas mass: H-beta or H-alpha (the [O III] mass has its own function).
type GasMassLine int

// The lines of IonisedGasMassBalmerMsun. Oiii5007 is refused there, as in the Rust crate.
const (
	GasHbeta GasMassLine = iota + 1
	GasHalpha
	GasOiii5007
)

// solarMass is GM / G with the standard deviation of both.
func (s Settings) solarMass() Value {
	gm, g := s.constant("solar_mass_parameter"), s.constant("gravitational_constant")
	v := gm.V / g.V
	rg, rgm := g.SD/g.V, gm.SD/gm.V
	return Value{v, v * math.Sqrt(rg*rg+rgm*rgm)}
}

// form is the three forms of one function of the settings and the inputs.
type form struct {
	limits []limit
	out    string
	core   func(Settings) func([]float64) core
}

func (f form) plain(s Settings, v ...float64) (float64, error) {
	if err := s.validate(); err != nil {
		return math.NaN(), err
	}
	return plain(f.limits, v, f.core(s), f.out)
}

func (f form) propagate(s Settings, v, u []float64, r [][]float64) (Propagated, error) {
	if err := s.validate(); err != nil {
		return Propagated{}, err
	}
	return propOf(f.limits, nil, v, u, r, f.core(s), f.out)
}

func (f form) u(s Settings, in ...Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) { return f.propagate(s, v, u, r) }, in...)
}

var maxVelocity = form{[]limit{anyFinite("velocity_shift_km_s"), from0("sigma_km_s")}, "velocity_shift_km_s",
	func(s Settings) func([]float64) core {
		return func(v []float64) core {
			k := s.numbers["outflow_velocity_sigma_factor"]
			sign := 1.0
			if v[0] < 0 {
				sign = -1
			}
			return core{value: math.Abs(v[0]) + k.V*v[1], grad: []float64{sign, k.V}, sets: []setTerm{{k.SD, v[1]}}}
		}
	}}

// OutflowMaxVelocityKmS gives |shift| + k sigma in km/s (k is the setting outflow_velocity_sigma_factor).
func OutflowMaxVelocityKmS(s Settings, velocityShiftKmS, sigmaKmS float64) (float64, error) {
	return maxVelocity.plain(s, velocityShiftKmS, sigmaKmS)
}

// OutflowMaxVelocityKmSPropagate is the low-level form. A shift within two standard deviations of 0 adds the note near_limit.
func OutflowMaxVelocityKmSPropagate(s Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	p, err := maxVelocity.propagate(s, values, stdDevs, correlation)
	if err == nil && p.Output.Warning == nil && stdDevs[0] > 0 && math.Abs(values[0]) <= 2*stdDevs[0] {
		p.Output.Warning = &Warning{Kind: NearLimit, Input: "velocity_shift_km_s"}
	}
	return p, err
}

// OutflowMaxVelocityKmSU is the form with standard deviations of the inputs and of the factor.
func OutflowMaxVelocityKmSU(s Settings, velocityShiftKmS, sigmaKmS Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return OutflowMaxVelocityKmSPropagate(s, v, u, r)
	},
		velocityShiftKmS, sigmaKmS)
}

func massSets(set Relation, c Value, value float64) []setTerm {
	m, l0, n0 := set["mass_msun"], set["luminosity_ref_erg_s"], set["density_ref_cm3"]
	return []setTerm{{m.SD, value / m.V}, {l0.SD, -value / l0.V}, {n0.SD, value / n0.V}, {c.SD, value / c.V}}
}

func massValue(set Relation, c Value, l, n, x float64) float64 {
	return set["mass_msun"].V * c.V * l * set["density_ref_cm3"].V / (set["luminosity_ref_erg_s"].V * n * math.Pow(10, x))
}

func balmerForm(set Relation) form {
	return form{[]limit{above0("luminosity_erg_s"), above0("density_cm3")}, "luminosity_erg_s",
		func(s Settings) func([]float64) core {
			return func(v []float64) core {
				c := s.numbers["density_condensation_factor"]
				value := massValue(set, c, v[0], v[1], 0)
				return core{value: value, grad: []float64{value / v[0], -value / v[1]}, sets: massSets(set, c, value)}
			}
		}}
}

func balmerSet(s Settings, line GasMassLine) (Relation, error) {
	switch line {
	case GasHbeta:
		return Relation(s.coefs["gas_mass_hbeta"]), nil
	case GasHalpha:
		return Relation(s.coefs["gas_mass_halpha"]), nil
	}
	return nil, &Error{Kind: KindOutOfRange, Argument: "line"}
}

// IonisedGasMassBalmerMsun gives the ionised gas mass from the luminosity of a Balmer line and the density.
func IonisedGasMassBalmerMsun(s Settings, line GasMassLine, luminosityErgS, densityCm3 float64) (float64, error) {
	set, err := balmerSet(s, line)
	if err != nil {
		return math.NaN(), err
	}
	return balmerForm(set).plain(s, luminosityErgS, densityCm3)
}

// IonisedGasMassBalmerMsunPropagate is the low-level form.
func IonisedGasMassBalmerMsunPropagate(s Settings, line GasMassLine, values, stdDevs []float64,
	correlation [][]float64) (Propagated, error) {
	set, err := balmerSet(s, line)
	if err != nil {
		return Propagated{}, err
	}
	return balmerForm(set).propagate(s, values, stdDevs, correlation)
}

// IonisedGasMassBalmerMsunU is the form with standard deviations of the inputs and the coefficients.
func IonisedGasMassBalmerMsunU(s Settings, line GasMassLine, luminosityErgS, densityCm3 Measured) (Uncertain, error) {
	return uForm(func(v, u []float64, r [][]float64) (Propagated, error) {
		return IonisedGasMassBalmerMsunPropagate(s, line, v, u, r)
	}, luminosityErgS, densityCm3)
}

var oiiiMass = form{[]limit{above0("luminosity_erg_s"), above0("density_cm3"), anyFinite("log_oxygen_to_solar")},
	"luminosity_erg_s", func(s Settings) func([]float64) core {
		return func(v []float64) core {
			set, c := Relation(s.coefs["gas_mass_oiii"]), s.numbers["density_condensation_factor"]
			value := massValue(set, c, v[0], v[1], v[2])
			return core{value: value, grad: []float64{value / v[0], -value / v[1], -value * math.Ln10}, sets: massSets(set, c, value)}
		}
	}}

// IonisedGasMassOiiiMsun gives the ionised gas mass from the [O III] luminosity, the density and the oxygen abundance.
func IonisedGasMassOiiiMsun(s Settings, luminosityErgS, densityCm3, logOxygenToSolar float64) (float64, error) {
	return oiiiMass.plain(s, luminosityErgS, densityCm3, logOxygenToSolar)
}

// IonisedGasMassOiiiMsunPropagate is the low-level form.
func IonisedGasMassOiiiMsunPropagate(s Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return oiiiMass.propagate(s, values, stdDevs, correlation)
}

// IonisedGasMassOiiiMsunU is the form with standard deviations.
func IonisedGasMassOiiiMsunU(s Settings, luminosityErgS, densityCm3, logOxygenToSolar Measured) (Uncertain, error) {
	return oiiiMass.u(s, luminosityErgS, densityCm3, logOxygenToSolar)
}

var outflowRate = form{[]limit{from0("mass_msun"), from0("velocity_km_s"), above0("radius_kpc")}, "mass_msun",
	func(s Settings) func([]float64) core {
		return func(v []float64) core {
			b, pc, jy := s.numbers["outflow_geometry_factor"], s.constant("parsec"), s.constant("julian_year")
			k := b.V * jy.V / pc.V // km/s over kpc: the factors 1e3 of km and of kpc cancel
			value := k * v[0] * v[1] / v[2]
			return core{value: value, grad: []float64{k * v[1] / v[2], k * v[0] / v[2], -value / v[2]},
				sets: []setTerm{{b.SD, value / b.V}, {pc.SD, -value / pc.V}, {jy.SD, value / jy.V}}}
		}
	}}

// MassOutflowRateMsunYr gives the mass outflow rate from the mass, the velocity and the radius in kpc.
func MassOutflowRateMsunYr(s Settings, massMsun, velocityKmS, radiusKpc float64) (float64, error) {
	return outflowRate.plain(s, massMsun, velocityKmS, radiusKpc)
}

// MassOutflowRateMsunYrPropagate is the low-level form.
func MassOutflowRateMsunYrPropagate(s Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return outflowRate.propagate(s, values, stdDevs, correlation)
}

// MassOutflowRateMsunYrU is the form with standard deviations.
func MassOutflowRateMsunYrU(s Settings, massMsun, velocityKmS, radiusKpc Measured) (Uncertain, error) {
	return outflowRate.u(s, massMsun, velocityKmS, radiusKpc)
}

var kineticPower = form{[]limit{from0("mass_rate_msun_yr"), from0("velocity_km_s"), from0("sigma_km_s")}, "mass_rate_msun_yr",
	func(s Settings) func([]float64) core {
		return func(v []float64) core {
			m, jy := s.solarMass(), s.constant("julian_year")
			k := ergPerJouleO * m.V / jy.V * mPerKmV * mPerKmV / 2
			q := v[1]*v[1] + 3*v[2]*v[2]
			value := k * v[0] * q
			return core{value: value, grad: []float64{k * q, k * v[0] * 2 * v[1], k * v[0] * 6 * v[2]},
				sets: []setTerm{{m.SD, value / m.V}, {jy.SD, -value / jy.V}}}
		}
	}}

// OutflowKineticPowerErgS gives the kinetic power of the outflow in erg/s.
func OutflowKineticPowerErgS(s Settings, massRateMsunYr, velocityKmS, sigmaKmS float64) (float64, error) {
	return kineticPower.plain(s, massRateMsunYr, velocityKmS, sigmaKmS)
}

// OutflowKineticPowerErgSPropagate is the low-level form.
func OutflowKineticPowerErgSPropagate(s Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return kineticPower.propagate(s, values, stdDevs, correlation)
}

// OutflowKineticPowerErgSU is the form with standard deviations.
func OutflowKineticPowerErgSU(s Settings, massRateMsunYr, velocityKmS, sigmaKmS Measured) (Uncertain, error) {
	return kineticPower.u(s, massRateMsunYr, velocityKmS, sigmaKmS)
}

var momentumRate = form{[]limit{from0("mass_rate_msun_yr"), from0("velocity_km_s")}, "mass_rate_msun_yr",
	func(s Settings) func([]float64) core {
		return func(v []float64) core {
			m, jy := s.solarMass(), s.constant("julian_year")
			k := dynPerNewton * m.V / jy.V * mPerKmV
			value := k * v[0] * v[1]
			return core{value: value, grad: []float64{k * v[1], k * v[0]},
				sets: []setTerm{{m.SD, value / m.V}, {jy.SD, -value / jy.V}}}
		}
	}}

// OutflowMomentumRateDyn gives the momentum rate of the outflow in dyn.
func OutflowMomentumRateDyn(s Settings, massRateMsunYr, velocityKmS float64) (float64, error) {
	return momentumRate.plain(s, massRateMsunYr, velocityKmS)
}

// OutflowMomentumRateDynPropagate is the low-level form.
func OutflowMomentumRateDynPropagate(s Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	return momentumRate.propagate(s, values, stdDevs, correlation)
}

// OutflowMomentumRateDynU is the form with standard deviations.
func OutflowMomentumRateDynU(s Settings, massRateMsunYr, velocityKmS Measured) (Uncertain, error) {
	return momentumRate.u(s, massRateMsunYr, velocityKmS)
}
