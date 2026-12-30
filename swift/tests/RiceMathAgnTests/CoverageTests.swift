import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    /// The text of the sources of the package that call the C library.
    func wrapped() throws -> String {
        let folder = repositoryRoot().appendingPathComponent("swift/Sources/RiceMathAgn")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
            .filter { $0.hasSuffix(".swift") && !$0.hasPrefix("Replay") }
        XCTAssertFalse(files.isEmpty, "no source file of the package found")
        return try files.map { try readText(folder.appendingPathComponent($0)) }.joined(separator: "\n")
    }

    func reasons() throws -> [String: String] {
        let text = try readText(repositoryRoot().appendingPathComponent("swift/not-in-this-package.tsv"))
        var table: [String: String] = [:]
        for line in text.split(separator: "\n") where !line.isEmpty {
            let parts = line.split(separator: "\t", maxSplits: 1).map(String.init)
            XCTAssertEqual(parts.count, 2, "a line of not-in-this-package.tsv needs a tab and a reason: \(line)")
            if parts.count == 2 { table[parts[0].replacingOccurrences(of: "rm_agn_", with: "")] = parts[1] }
        }
        return table
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try headerFunctionNames()
        XCTAssertFalse(names.isEmpty, "no function found in the C header")
        let source = try wrapped()
        let reasons = try reasons()
        var missing: [String] = []
        for name in names where !source.contains("rm_agn_\(name)(") && reasons[name] == nil {
            missing.append(name)
        }
        XCTAssertTrue(missing.isEmpty, "no Swift call and no reason for: \(missing.joined(separator: ", "))")
        for (name, reason) in reasons {
            XCTAssertTrue(names.contains(name), "the reason file names a function that is not in the header: \(name)")
            XCTAssertFalse(reason.isEmpty, "empty reason for \(name)")
            XCTAssertFalse(source.contains("rm_agn_\(name)("), "\(name) has a call and a reason")
        }
        print("functions in the header: \(names.count), with a reason and no call: \(reasons.count)")
    }
}
