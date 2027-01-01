package agn

import (
	"fmt"
	"math"
)

// BatchError is the error of a Batch call: a wrong length (Index is -1; nothing is written) or the first
// element for which the plain function gives an error (that element is NaN, or Invalid for a class).
type BatchError struct {
	Index    int
	Argument string // the argument with the wrong length; empty for an element error
	Err      error  // the error of the element; nil for a length error
}

func (e *BatchError) Error() string {
	if e.Err == nil {
		return fmt.Sprintf("batch: argument %s has the wrong length", e.Argument)
	}
	return fmt.Sprintf("batch: element %d: %v", e.Index, e.Err)
}

// Unwrap gives the error of the element.
func (e *BatchError) Unwrap() error { return e.Err }

// Invalid is the class that a class batch writes for an element with an error.
const Invalid EmissionLineClass = -1

type column struct {
	name string
	n    int
}

func checkLengths(n int, cols ...column) error {
	for _, c := range cols {
		if c.n != n {
			return &BatchError{Index: -1, Argument: c.name}
		}
	}
	return nil
}

// batchFloat runs f on each element; out has the length of the inputs.
func batchFloat(out []float64, cols []column, f func(i int) (float64, error)) error {
	if err := checkLengths(len(out), cols...); err != nil {
		return err
	}
	var first error
	for i := range out {
		v, err := f(i)
		if err != nil {
			v = math.NaN()
			if first == nil {
				first = &BatchError{Index: i, Err: err}
			}
		}
		out[i] = v
	}
	return first
}

func batchClass(out []EmissionLineClass, cols []column, f func(i int) (EmissionLineClass, error)) error {
	if err := checkLengths(len(out), cols...); err != nil {
		return err
	}
	var first error
	for i := range out {
		v, err := f(i)
		if err != nil {
			v = Invalid
			if first == nil {
				first = &BatchError{Index: i, Err: err}
			}
		}
		out[i] = v
	}
	return first
}

// VirialLogMassMsunBatch is VirialLogMassMsun for each element.
func VirialLogMassMsunBatch(set Relation, lineWidthKmS, luminosityErgS, out []float64) error {
	return batchFloat(out, []column{{"line_width_km_s", len(lineWidthKmS)}, {"luminosity_erg_s", len(luminosityErgS)}},
		func(i int) (float64, error) { return VirialLogMassMsun(set, lineWidthKmS[i], luminosityErgS[i]) })
}

// SingleEpochLogMassMsunBatch is SingleEpochLogMassMsun for each element; the line is the same for all.
func SingleEpochLogMassMsunBatch(s Settings, line BroadLine, lineWidthKmS, luminosityErgS, out []float64) error {
	return batchFloat(out, []column{{"line_width_km_s", len(lineWidthKmS)}, {"luminosity_erg_s", len(luminosityErgS)}},
		func(i int) (float64, error) {
			return SingleEpochLogMassMsun(s, line, lineWidthKmS[i], luminosityErgS[i])
		})
}

// EddingtonRatioBatch is EddingtonRatio for each element.
func EddingtonRatioBatch(s Settings, luminosityBolErgS, massMsun, out []float64) error {
	return batchFloat(out, []column{{"luminosity_bol_erg_s", len(luminosityBolErgS)}, {"mass_msun", len(massMsun)}},
		func(i int) (float64, error) { return EddingtonRatio(s, luminosityBolErgS[i], massMsun[i]) })
}

// BolometricLuminosityContinuumErgSBatch is BolometricLuminosityContinuumErgS for each element; the band is the same for all.
func BolometricLuminosityContinuumErgSBatch(s Settings, band ContinuumBand, luminosityErgS, out []float64) error {
	return batchFloat(out, []column{{"luminosity_erg_s", len(luminosityErgS)}},
		func(i int) (float64, error) { return BolometricLuminosityContinuumErgS(s, band, luminosityErgS[i]) })
}

// NiiClassBatch is NiiClass for each element.
func NiiClassBatch(s Settings, logNiiHa, logOiiiHb []float64, out []EmissionLineClass) error {
	return batchClass(out, []column{{"log_nii_ha", len(logNiiHa)}, {"log_oiii_hb", len(logOiiiHb)}},
		func(i int) (EmissionLineClass, error) { return NiiClass(s, logNiiHa[i], logOiiiHb[i]) })
}

// SiiClassBatch is SiiClass for each element.
func SiiClassBatch(s Settings, logSiiHa, logOiiiHb []float64, out []EmissionLineClass) error {
	return batchClass(out, []column{{"log_sii_ha", len(logSiiHa)}, {"log_oiii_hb", len(logOiiiHb)}},
		func(i int) (EmissionLineClass, error) { return SiiClass(s, logSiiHa[i], logOiiiHb[i]) })
}

// OiClassBatch is OiClass for each element.
func OiClassBatch(s Settings, logOiHa, logOiiiHb []float64, out []EmissionLineClass) error {
	return batchClass(out, []column{{"log_oi_ha", len(logOiHa)}, {"log_oiii_hb", len(logOiiiHb)}},
		func(i int) (EmissionLineClass, error) { return OiClass(s, logOiHa[i], logOiiiHb[i]) })
}

// DoublePowerLawPerDexBatch is DoublePowerLawPerDex for each element.
func DoublePowerLawPerDexBatch(logLuminosity []float64, logLuminosityStar, phiStar, gamma1, gamma2 float64, out []float64) error {
	return batchFloat(out, []column{{"log_luminosity", len(logLuminosity)}}, func(i int) (float64, error) {
		return DoublePowerLawPerDex(logLuminosity[i], logLuminosityStar, phiStar, gamma1, gamma2)
	})
}

// DoublePowerLawPerMagBatch is DoublePowerLawPerMag for each element.
func DoublePowerLawPerMagBatch(absoluteMagnitude []float64, magnitudeStar, phiStarPerMag, alpha, beta float64, out []float64) error {
	return batchFloat(out, []column{{"absolute_magnitude", len(absoluteMagnitude)}}, func(i int) (float64, error) {
		return DoublePowerLawPerMag(absoluteMagnitude[i], magnitudeStar, phiStarPerMag, alpha, beta)
	})
}

// BolometricLfPerDexMpc3Batch is BolometricLfPerDexMpc3 for each element.
func BolometricLfPerDexMpc3Batch(s Settings, logLuminosityBolErgS, redshift, out []float64) error {
	return batchFloat(out, []column{{"log_luminosity_bol_erg_s", len(logLuminosityBolErgS)}, {"redshift", len(redshift)}},
		func(i int) (float64, error) { return BolometricLfPerDexMpc3(s, logLuminosityBolErgS[i], redshift[i]) })
}
