import Foundation
import RiceMathAgn
import XCTest

final class ReplayTests: XCTestCase {
    func files() throws -> [URL] {
        let folder = repositoryRoot().appendingPathComponent("tests/data")
        let names = try FileManager.default.contentsOfDirectory(atPath: folder.path).filter { $0.hasSuffix(".tsv") }
        return names.sorted().map { folder.appendingPathComponent($0) }
    }

    func testReplayOfTheReferenceData() throws {
        var replayed = 0
        var seen = Set<String>()
        for file in try files() {
            let lines = try readText(file).split(separator: "\n", omittingEmptySubsequences: true)
            let header = lines[0].split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            guard let fc = header.firstIndex(of: "function"), let sc = header.firstIndex(of: "set"),
                  let ac = header.firstIndex(where: { ["args", "inputs", "arguments"].contains($0) }),
                  let vc = header.firstIndex(of: "value") else { continue }
            var inFile = 0
            for (index, line) in lines.enumerated().dropFirst() {
                let f = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
                guard f.count > vc, let want = Double(f[vc]) else { continue }
                let parts = f[ac].split(separator: ";").map { Double($0) }
                guard !parts.contains(where: { $0 == nil }) else { continue }
                let args = parts.compactMap { $0 }
                let keyed = f[sc] != "-"
                guard let entry = replayTable.first(where: {
                    $0.name == f[fc] && $0.count == args.count && $0.keyed == keyed
                }) else { continue }
                let got: Double
                do { got = try entry.call(f[sc], args) } catch let error as AgnError {
                    if keyed && error.kind == .configUnknownSet { continue }
                    XCTFail("\(file.lastPathComponent):\(index + 1) \(f[fc]): \(error)")
                    continue
                }
                XCTAssertTrue(close(got, want, tolerance: 1e-12),
                              "\(file.lastPathComponent):\(index + 1) \(f[fc]): got \(got), want \(want)")
                replayed += 1
                inFile += 1
                seen.insert(f[fc])
            }
            XCTAssertGreaterThan(inFile, 0, "\(file.lastPathComponent): no row replayed")
        }
        XCTAssertGreaterThan(replayed, 100, "only \(replayed) rows replayed")
        let none = replayTable.map(\.name).filter { !seen.contains($0) }
        print("rows replayed: \(replayed); functions with no replay data (not a failure): "
              + none.joined(separator: ", "))
    }

    func testFloatFormsAgreeWithTheDoubleForms() throws {
        let d = try eddingtonRatio(luminosityBolErgS: 1.0e37, massMsun: 1.0e6)
        let f = try eddingtonRatio(luminosityBolErgS: Float(1.0e37), massMsun: Float(1.0e6))
        XCTAssertTrue(close(Double(f), d, tolerance: 1e-5), "float \(f), double \(d)")
    }
}
