import CRiceMathAgn

/// A number with its standard deviation (0 means an exact number).
public struct Measured: Sendable, Equatable {
    /// The nominal value.
    public var value: Double
    /// The standard deviation.
    public var stdDev: Double

    /// Makes a measured number.
    public init(_ value: Double, stdDev: Double = 0) {
        self.value = value
        self.stdDev = stdDev
    }

    var c: rm_agn_measured { rm_agn_measured(value: value, std_dev: stdDev) }
}

/// The kind of a warning on a result.
public enum WarningKind: Int32, Sendable {
    /// An input is near the limit of the function.
    case nearLimit = 1
    /// An input is outside the range of the calibration.
    case outsideCalibration = 2
}

/// A note on a result: the kind and the name of the input that caused it.
public struct Warning: Sendable, Equatable {
    /// The kind.
    public let kind: WarningKind
    /// The name of the input, or nil.
    public let input: String?
}

func makeWarning(_ kind: Int32, _ input: UnsafePointer<CChar>?, _ length: Int) -> Warning? {
    guard let k = WarningKind(rawValue: kind) else { return nil }
    return Warning(kind: k, input: text(input, length))
}

/// A result with a standard deviation.
public struct Uncertain: Sendable, Equatable {
    /// The value.
    public let value: Double
    /// The standard deviation.
    public let stdDev: Double
    /// The note, or nil when there is none.
    public let warning: Warning?

    init(_ c: rm_agn_uncertain) {
        value = c.value
        stdDev = c.std_dev
        warning = makeWarning(c.warning_kind, c.warning_input, c.warning_input_len)
    }
}

/// A result with the parts of its uncertainty.
public struct Budget: Sendable, Equatable {
    /// The value.
    public let value: Double
    /// The part from the inputs of the caller.
    public let fromInputs: Double
    /// The part from the settings.
    public let fromSettings: Double
    /// The part from the scatter of the relation.
    public let scatter: Double
    /// The total.
    public let total: Double
    /// The note, or nil when there is none.
    public let warning: Warning?

    init(_ c: rm_agn_budget) {
        value = c.value
        fromInputs = c.from_inputs
        fromSettings = c.from_settings
        scatter = c.scatter
        total = c.total
        warning = makeWarning(c.warning_kind, c.warning_input, c.warning_input_len)
    }
}

/// The result of a `Propagate` call: the result and the derivative for each input.
public struct Propagated: Sendable, Equatable {
    /// The result with its standard deviation.
    public let result: Uncertain
    /// The derivative of the value for each input.
    public let gradient: [Double]
}

/// An error of the library.
public struct AgnError: Error, Sendable, CustomStringConvertible {
    /// The kind.
    public let kind: AgnErrorKind
    /// The status code of the C library.
    public let status: Int32
    /// The name of the argument or key, or nil.
    public let argument: String?
    /// The reason, or nil.
    public let reason: String?
    /// The line of a config error, or 0.
    public let line: UInt32
    /// The index of the element that failed in a `Batch` call, or nil.
    public let failedIndex: Int?

    init(status: Int32, detail: rm_agn_detail, failedIndex: Int?) {
        self.status = status
        kind = AgnErrorKind(rawValue: status) ?? .unknown
        argument = text(detail.argument, detail.argument_len)
        reason = text(detail.reason, detail.reason_len)
        line = detail.line
        self.failedIndex = failedIndex
    }

    init(shape argument: String) {
        status = -1
        kind = .badShape
        self.argument = argument
        reason = "the arrays have different lengths or the wrong size"
        line = 0
        failedIndex = nil
    }

    /// The kind and the argument.
    public var description: String {
        guard let argument else { return "\(kind)" }
        return "\(kind) (\(argument))"
    }
}

func text(_ pointer: UnsafePointer<CChar>?, _ length: Int) -> String? {
    guard let pointer, length > 0 else { return nil }
    let bytes = UnsafeBufferPointer(start: UnsafeRawPointer(pointer).assumingMemoryBound(to: UInt8.self),
                                    count: length)
    return String(decoding: bytes, as: UTF8.self)
}

func check(_ status: Int32, _ detail: rm_agn_detail, failedIndex: Int? = nil) throws {
    if status != 0 {
        throw AgnError(status: status, detail: detail, failedIndex: failedIndex)
    }
}

func withKey<R>(_ key: String, _ body: (UnsafePointer<CChar>?, Int) -> R) -> R {
    key.withCString { body($0, key.utf8.count) }
}

func flatten(_ matrix: [[Double]], size: Int) throws -> [Double] {
    guard matrix.count == size, matrix.allSatisfy({ $0.count == size }) else {
        throw AgnError(shape: "correlation")
    }
    return matrix.flatMap { $0 }
}
