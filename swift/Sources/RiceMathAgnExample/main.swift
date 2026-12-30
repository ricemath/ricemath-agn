import RiceMathAgn

do {
    let ratio = try eddingtonRatio(luminosityBolErgS: 1.0e45, massMsun: 1.0e8)
    print("Eddington ratio: \(ratio)")
} catch {
    print("error: \(error)")
}
