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

// Fingerprint is the FNV-1a hash (64 bit) of the text of YAML. It identifies a set of settings.
func (s Settings) Fingerprint() uint64 {
	h := uint64(0xcbf29ce484222325)
	for _, b := range []byte(s.YAML()) {
		h ^= uint64(b)
		h *= 0x100000001b3
	}
	return h
}

// Validate checks that each value is finite and in its range: OutOfRange or NegativeStdDev (line 0).
func (s Settings) Validate() error {
	badSD := func(x float64) bool { return !(x >= 0) || math.IsInf(x, 0) }
	for _, f := range settingTable {
		if f.Set {
			for _, c := range s.coefs[f.Key] {
				if math.IsNaN(c.V) || math.IsInf(c.V, 0) {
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
