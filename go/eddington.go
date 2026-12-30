package agn

import "math"

const (
	ergPerJoule = 1.0e7 // 1 W = 1e7 erg/s
	pi4         = 4 * math.Pi
)

// validate checks that each setting is finite and in its range (spec/settings.tsv).
func (s Settings) validate() error {
	for _, f := range settingTable {
		if f.Set {
			for _, c := range s.coefs[f.Key] {
				if math.IsNaN(c.V) || math.IsNaN(c.SD) {
					return &Error{Kind: KindOutOfRange, Argument: "settings"}
				}
			}
			continue
		}
		v := s.numbers[f.Key]
		if !inRange(settingIndex[f.Key], v.V) || !(v.SD >= 0) || math.IsInf(v.SD, 0) {
			return &Error{Kind: KindOutOfRange, Argument: "settings"}
		}
	}
	return nil
}

func (s Settings) constant(name string) Value { return s.coefs["constants"][name] }

// relTerm is the coefficient term for a setting m that enters the value as m^e.
func relTerm(value float64, m Value, e float64) setTerm { return setTerm{m.SD, value * e / m.V} }

func (s Settings) mu() Value { return s.numbers["electron_mean_molecular_weight"] }

func coreA(s Settings) func([]float64) core {
	return func(v []float64) core {
		gm, mp, cl, st := s.constant("solar_mass_parameter"), s.constant("proton_mass"),
			s.constant("speed_of_light"), s.constant("thomson_cross_section")
		mu := s.mu()
		value := ergPerJoule * pi4 * gm.V * v[0] * mp.V * cl.V * mu.V / st.V
		return core{value: value, grad: []float64{value / v[0]}, sets: []setTerm{
			relTerm(value, gm, 1), relTerm(value, mp, 1), relTerm(value, cl, 1), relTerm(value, mu, 1),
			relTerm(value, st, -1)}}
	}
}

func coreB(s Settings) func([]float64) core {
	return func(v []float64) core {
		gm, cl := s.constant("solar_mass_parameter"), s.constant("speed_of_light")
		// kappa in cm^2/g is 0.1 kappa m^2/kg, so 4 pi G M c / kappa carries a factor 10.
		value := ergPerJoule * 10 * pi4 * gm.V * v[0] * cl.V / v[1]
		return core{value: value, grad: []float64{value / v[0], -value / v[1]}, sets: []setTerm{
			relTerm(value, gm, 1), relTerm(value, cl, 1)}}
	}
}

var (
	limMass      = []limit{above0("mass_msun")}
	limMassKappa = []limit{above0("mass_msun"), above0("opacity_cm2_g")}
)

// EddingtonLuminosityErgS gives the Eddington luminosity in erg/s with the settings s.
func EddingtonLuminosityErgS(s Settings, massMsun float64) (float64, error) {
	if err := s.validate(); err != nil {
		return math.NaN(), err
	}
	return plain(limMass, []float64{massMsun}, coreA(s), "mass_msun")
}

// EddingtonLuminosityErgSPropagate is the low-level form: correlation (nil for none) and the gradient.
func EddingtonLuminosityErgSPropagate(s Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err := s.validate(); err != nil {
		return Propagated{}, err
	}
	return propagate(limMass, nil, values, stdDevs, correlation, coreA(s), "mass_msun")
}

// EddingtonLuminosityErgSU is the form with a standard deviation of the mass and of the settings.
func EddingtonLuminosityErgSU(s Settings, massMsun Measured) (Uncertain, error) {
	p, err := EddingtonLuminosityErgSPropagate(s, []float64{massMsun.Value}, []float64{massMsun.StdDev}, nil)
	return p.Output, err
}

// EddingtonLuminosityOpacityErgS gives the Eddington luminosity for an opacity in cm^2/g.
func EddingtonLuminosityOpacityErgS(s Settings, massMsun, opacityCm2G float64) (float64, error) {
	if err := s.validate(); err != nil {
		return math.NaN(), err
	}
	return plain(limMassKappa, []float64{massMsun, opacityCm2G}, coreB(s), "mass_msun")
}

// EddingtonLuminosityOpacityErgSPropagate is the low-level form.
func EddingtonLuminosityOpacityErgSPropagate(s Settings, values, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err := s.validate(); err != nil {
		return Propagated{}, err
	}
	return propagate(limMassKappa, nil, values, stdDevs, correlation, coreB(s), "mass_msun")
}

// EddingtonLuminosityOpacityErgSU is the form with standard deviations of the mass and the opacity.
func EddingtonLuminosityOpacityErgSU(s Settings, massMsun, opacityCm2G Measured) (Uncertain, error) {
	p, err := EddingtonLuminosityOpacityErgSPropagate(s, []float64{massMsun.Value, opacityCm2G.Value},
		[]float64{massMsun.StdDev, opacityCm2G.StdDev}, nil)
	return p.Output, err
}
