package agn

import "fmt"

// The example of docs/guide/numbers-with-an-uncertainty.md.
func Example_guide() {
	s := DefaultSettings()
	r, _ := EddingtonLuminosityErgSU(s, Measured{Value: 1e8, StdDev: 1e7})
	fmt.Printf("uncertain: %.4e +/- %.4e erg/s\n", r.Value, r.StdDev)
	// Output:
	// uncertain: 1.2571e+46 +/- 1.2571e+45 erg/s
}
