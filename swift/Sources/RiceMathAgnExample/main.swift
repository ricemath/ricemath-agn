import RiceMathAgn

// A plain call.
let ratio = try eddingtonRatio(luminosityBolErgS: 1.0e45, massMsun: 1.0e8)
print("Eddington ratio: \(ratio)")

// The same call with a standard deviation on each input.
let u = try eddingtonRatioU(
    luminosityBolErgS: Measured(1.0e45, stdDev: 1.0e44),
    massMsun: Measured(1.0e8, stdDev: 1.0e7))
print("value: \(u.value)")
print("standard deviation: \(u.stdDev)")
print("warning: \(String(describing: u.warning))")

// A call that the library refuses throws an AgnError.
do {
    _ = try eddingtonRatio(luminosityBolErgS: -1.0, massMsun: 1.0e8)
} catch let error as AgnError {
    print("kind: \(error.kind)")
    print("argument: \(error.argument ?? "none")")
}
