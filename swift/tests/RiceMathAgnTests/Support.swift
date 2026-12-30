import Foundation

/// The root of the repository: this file is swift/tests/RiceMathAgnTests/Support.swift.
func repositoryRoot() -> URL {
    var url = URL(fileURLWithPath: #filePath)
    for _ in 0..<4 { url.deleteLastPathComponent() }
    return url
}

/// Reads a text file; a missing file is a failure of the test, never a skip.
func readText(_ url: URL) throws -> String {
    try String(contentsOf: url, encoding: .utf8)
}

/// True when got agrees with want at the relative tolerance (absolute when want is 0).
func close(_ got: Double, _ want: Double, tolerance: Double) -> Bool {
    abs(got - want) <= tolerance * (want == 0 ? 1 : abs(want))
}

/// Gives the names of the functions of the C header, without the prefix.
func headerFunctionNames() throws -> [String] {
    let text = try readText(repositoryRoot().appendingPathComponent("capi/include/ricemath_agn.h"))
    let regex = try NSRegularExpression(pattern: #"int32_t rm_agn_(\w+)\("#)
    let range = NSRange(text.startIndex..., in: text)
    return regex.matches(in: text, range: range).compactMap { match in
        Range(match.range(at: 1), in: text).map { String(text[$0]) }
    }
}
