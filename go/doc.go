// Package agn calculates the formulas of AGN astrophysics: the Eddington limit and
// accretion rate, bolometric corrections, black hole masses from the virial method,
// host galaxy relations, emission line diagnostics, outflows, luminosity functions,
// and X-ray and radio relations.
//
// The package is a pure Go port of the Rust crate ricemath-agn. It uses only the Go
// standard library, reads no file and no environment variable, and allocates no
// memory of its own beyond the values it returns.
//
// A short example gives the Eddington luminosity of a black hole of 10^8 solar masses
// with a standard deviation of 10^7 solar masses:
//
//	s := agn.DefaultSettings()
//	r, err := agn.EddingtonLuminosityErgSU(s, agn.Measured{Value: 1e8, StdDev: 1e7})
//	if err != nil {
//		log.Fatal(err)
//	}
//	fmt.Printf("%.4e +/- %.4e erg/s\n", r.Value, r.StdDev)
//
// The functions, their units and their settings are listed in the README of the
// package folder, in its Functions section.
package agn
