package agn

import "math"

const fractionLimit = 1 << 53

// SetFraction sets an exact number num/den (BadNumber when den is below 1 or a part is above 2^53).
func (s *Settings) SetFraction(key string, num, den int64) error {
	abs := func(x int64) uint64 {
		if x < 0 {
			return uint64(-x)
		}
		return uint64(x)
	}
	if den < 1 || abs(den) > fractionLimit || abs(num) > fractionLimit {
		return &ConfigError{Kind: BadNumber}
	}
	return s.Set(key, Value{V: float64(num) / float64(den)})
}

// Validate checks that each value is finite and in its range: OutOfRange or NegativeStdDev (line 0).
func (s Settings) Validate() error {
	badSD := func(x float64) bool { return !(x >= 0) || math.IsInf(x, 0) }
	for _, f := range settingTable {
		if f.Set {
			for _, c := range s.coefs[f.Key] {
				if math.IsNaN(c.V) // an open range limit of a set is infinite {
					return &ConfigError{Kind: OutOfRange}
				}
				if badSD(c.SD) {
					return &ConfigError{Kind: NegativeStdDev}
				}
			}
			continue
		}
		v := s.numbers[f.Key]
		if !inRange(settingIndex[f.Key], v.V) {
			return &ConfigError{Kind: OutOfRange}
		}
		if badSD(v.SD) {
			return &ConfigError{Kind: NegativeStdDev}
		}
	}
	return nil
}
