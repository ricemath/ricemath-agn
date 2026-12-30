import Foundation
import RiceMathAgn
import XCTest

final class BehaviourTests: XCTestCase {
    func testErrorKindAndArgument() {
        XCTAssertThrowsError(try eddingtonRatio(luminosityBolErgS: -1.0, massMsun: 1.0e8)) { error in
            guard let error = error as? AgnError else { return XCTFail("not an AgnError: \(error)") }
            XCTAssertEqual(error.kind, .outOfRange)
            XCTAssertEqual(error.argument, "luminosity_bol_erg_s")
            XCTAssertEqual(error.status, 10)
            XCTAssertEqual(error.description, "outOfRange (luminosity_bol_erg_s)")
        }
    }

    func testProcessGoesOnAfterError() throws {
        _ = try? eddingtonRatio(luminosityBolErgS: -1.0, massMsun: 1.0e8)
        let ratio = try eddingtonRatio(luminosityBolErgS: 1.0e45, massMsun: 1.0e8)
        XCTAssertEqual(ratio, 0.0795503694336722, accuracy: 1e-15)
    }

    func testUncertainResultHasStdDevAndNoWarning() throws {
        let u = try eddingtonRatioU(luminosityBolErgS: Measured(1.0e45, stdDev: 1.0e44),
                                    massMsun: Measured(1.0e8, stdDev: 1.0e7))
        XCTAssertEqual(u.value, 0.0795503694336722, accuracy: 1e-15)
        XCTAssertEqual(u.stdDev, 0.011250121134488936, accuracy: 1e-12)
        XCTAssertNil(u.warning)
    }

    func testPropagateAndBudget() throws {
        let c = try eddingtonRatioPropagate(
            luminosityBolErgS: Measured(1.0e45, stdDev: 1.0e44), massMsun: Measured(1.0e8, stdDev: 1.0e7),
            correlation: [[1.0, 0.5], [0.5, 1.0]])
        XCTAssertEqual(c.result.stdDev, 0.00795503694336722, accuracy: 1e-12)
        XCTAssertEqual(c.gradient.count, 2)
        XCTAssertThrowsError(try eddingtonRatioPropagate(
            luminosityBolErgS: Measured(1.0e45), massMsun: Measured(1.0e8), correlation: [[1.0]])) { error in
            XCTAssertEqual((error as? AgnError)?.kind, .badShape)
        }
    }

    func testBatchAndItsFailedIndex() throws {
        let values = try eddingtonRatioBatch(luminosityBolErgS: [1.0e45, 2.0e45], massMsun: [1.0e8, 1.0e8])
        XCTAssertEqual(values.count, 2)
        XCTAssertEqual(values[1], 2 * values[0], accuracy: 1e-12)
        XCTAssertThrowsError(try eddingtonRatioBatch(luminosityBolErgS: [1.0e45, -1.0], massMsun: [1.0e8, 1.0e8])) {
            XCTAssertEqual(($0 as? AgnError)?.failedIndex, 1)
        }
        XCTAssertThrowsError(try eddingtonRatioBatch(luminosityBolErgS: [1.0], massMsun: [1.0, 2.0])) {
            XCTAssertEqual(($0 as? AgnError)?.kind, .badShape)
        }
    }

    func testSettingsChangeTheResult() throws {
        let settings = Settings()
        let before = try eddingtonLuminosityErgSWith(settings: settings, massMsun: 1.0e8)
        XCTAssertEqual(before, try eddingtonLuminosityErgS(massMsun: 1.0e8), accuracy: before * 1e-14)
        XCTAssertThrowsError(try settings.set("no_such_key", 1.0)) {
            XCTAssertEqual(($0 as? AgnError)?.kind, .configUnknownKey)
        }
        XCTAssertFalse(try settings.yaml().isEmpty)
        XCTAssertFalse(try Settings.describe().isEmpty)
    }

    func testFourThreads() throws {
        let want = try eddingtonRatio(luminosityBolErgS: 1.0e45, massMsun: 1.0e8)
        let group = DispatchGroup()
        let failures = FailureCounter()
        for _ in 0..<4 {
            group.enter()
            Thread.detachNewThread {
                for i in 0..<2000 {
                    let got = try? eddingtonRatio(luminosityBolErgS: 1.0e45, massMsun: 1.0e8)
                    let bad = try? eddingtonRatio(luminosityBolErgS: -1.0 - Double(i), massMsun: 1.0e8)
                    if got != want || bad != nil { failures.add() }
                }
                group.leave()
            }
        }
        group.wait()
        XCTAssertEqual(failures.count, 0)
    }
}

final class FailureCounter: @unchecked Sendable {
    private let lock = NSLock()
    private var value = 0
    var count: Int { lock.lock(); defer { lock.unlock() }; return value }
    func add() { lock.lock(); value += 1; lock.unlock() }
}
