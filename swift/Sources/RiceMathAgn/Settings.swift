import CRiceMathAgn

/// The description of one setting.
public struct SettingInfo: Sendable, Equatable {
    /// The key.
    public let key: String
    /// The unit, or "-".
    public let unit: String
    /// The citation of the default.
    public let citation: String
    /// The locator in the citation, or "-".
    public let locator: String
    /// A short description.
    public let text: String
    /// True when the default is an exact number.
    public let exact: Bool
}

/// The settings block: the constants of the papers. A new block has the defaults.
/// Do not change one block from two threads at the same time. Calls that only read it are safe.
public final class Settings: @unchecked Sendable {
    let storage: UnsafeMutableRawPointer
    var pointer: UnsafeRawPointer { UnsafeRawPointer(storage) }

    /// The default settings that a call without a settings argument uses.
    public static let standard = Settings()

    /// Makes a block with the default settings.
    public init() {
        var size = 0
        var align = 0
        var detail = rm_agn_detail()
        guard rm_agn_settings_size(&size, &detail) == 0, rm_agn_settings_align(&align, &detail) == 0 else {
            fatalError("the C library gave no settings size")
        }
        storage = UnsafeMutableRawPointer.allocate(byteCount: size, alignment: align)
        guard rm_agn_settings_default(storage, &detail) == 0 else {
            fatalError("the C library gave no default settings")
        }
    }

    deinit { storage.deallocate() }

    /// Reads a value and its standard deviation by key.
    public func get(_ key: String) throws -> Measured {
        var out = rm_agn_measured()
        var detail = rm_agn_detail()
        let status = withKey(key) { rm_agn_settings_get(pointer, $0, $1, &out, &detail) }
        try check(status, detail)
        return Measured(out.value, stdDev: out.std_dev)
    }

    /// Sets a value and its standard deviation by key.
    public func set(_ key: String, _ value: Double, stdDev: Double = 0) throws {
        var detail = rm_agn_detail()
        let status = withKey(key) { rm_agn_settings_set(storage, $0, $1, value, stdDev, &detail) }
        try check(status, detail)
    }

    /// Sets a value by key to the fraction numerator / denominator.
    public func setFraction(_ key: String, _ numerator: Int64, _ denominator: Int64) throws {
        var detail = rm_agn_detail()
        let status = withKey(key) { rm_agn_settings_set_fraction(storage, $0, $1, numerator, denominator, &detail) }
        try check(status, detail)
    }

    /// Selects a named set for a key.
    public func setNamed(_ key: String, _ setKey: String) throws {
        var detail = rm_agn_detail()
        let status = withKey(key) { kp, kl in
            withKey(setKey) { sp, sl in rm_agn_settings_set_named(storage, kp, kl, sp, sl, &detail) }
        }
        try check(status, detail)
    }

    /// Applies the text of a YAML file (section `agn`). Gives the number of lines applied.
    @discardableResult
    public func applyYaml(_ yaml: String) throws -> Int {
        var applied = 0
        var detail = rm_agn_detail()
        let status = withKey(yaml) { rm_agn_settings_apply_yaml(storage, $0, $1, &applied, &detail) }
        try check(status, detail)
        return applied
    }

    /// Applies the text of a `.env` file. Gives the number of lines applied.
    @discardableResult
    public func applyEnvText(_ envText: String) throws -> Int {
        var applied = 0
        var detail = rm_agn_detail()
        let status = withKey(envText) { rm_agn_settings_apply_env_text(storage, $0, $1, &applied, &detail) }
        try check(status, detail)
        return applied
    }

    /// Applies one environment variable. Gives false when the name is not for this library.
    @discardableResult
    public func applyEnvVar(_ name: String, _ value: String) throws -> Bool {
        var applied: Int32 = 0
        var detail = rm_agn_detail()
        let status = withKey(name) { np, nl in
            withKey(value) { vp, vl in rm_agn_settings_apply_env_var(storage, np, nl, vp, vl, &applied, &detail) }
        }
        try check(status, detail)
        return applied != 0
    }

    /// Writes the settings as YAML text.
    public func yaml() throws -> String {
        var needed = 0
        var detail = rm_agn_detail()
        var buffer = [CChar](repeating: 0, count: 8192)
        for _ in 0..<2 {
            let capacity = buffer.count
            let status = buffer.withUnsafeMutableBufferPointer {
                rm_agn_settings_yaml(pointer, $0.baseAddress, capacity, &needed, &detail)
            }
            if status == RM_AGN_BUFFER_TOO_SMALL {
                buffer = [CChar](repeating: 0, count: needed + 1)
                continue
            }
            try check(status, detail)
            return text(buffer, needed) ?? ""
        }
        throw AgnError(shape: "yaml")
    }

    /// Checks that each value is finite and in its range. Throws when it is not.
    public func validate() throws {
        var detail = rm_agn_detail()
        try check(rm_agn_settings_validate(pointer, &detail), detail)
    }

    /// A number that is the same for equal settings.
    public func fingerprint() throws -> UInt64 {
        var out: UInt64 = 0
        var detail = rm_agn_detail()
        try check(rm_agn_settings_fingerprint(pointer, &out, &detail), detail)
        return out
    }

    /// Lists each setting with its unit, citation and description.
    public static func describe() throws -> [SettingInfo] {
        var count = 0
        var detail = rm_agn_detail()
        try check(rm_agn_settings_info_count(&count, &detail), detail)
        var list: [SettingInfo] = []
        for index in 0..<count {
            var info = rm_agn_setting_info()
            try check(rm_agn_settings_info(index, &info, &detail), detail)
            list.append(SettingInfo(
                key: text(info.key, info.key_len) ?? "", unit: text(info.unit, info.unit_len) ?? "-",
                citation: text(info.citation, info.citation_len) ?? "",
                locator: text(info.locator, info.locator_len) ?? "-",
                text: text(info.text, info.text_len) ?? "", exact: info.exact != 0))
        }
        return list
    }
}
