import Combine
import Foundation

public enum ProviderToggleField: String, Sendable {
    case enabled
    case notch
}

public enum BrimTab: String, CaseIterable, Sendable {
    case overview
    case settings
}

public enum CoreBridgeError: LocalizedError, Sendable {
    case cliNotFound(searchedPaths: [String])
    case nonZeroExit(code: Int32, stderr: String)
    case timedOut(seconds: Int)
    case decodeFailed(String)
    case launchFailed(String)

    public var errorDescription: String? {
        switch self {
        case .cliNotFound(let paths):
            return "brim-cli not found (checked: \(paths.joined(separator: ", "))). Run scripts/install-macos.sh or build brim-cli."
        case .nonZeroExit(let code, let stderr):
            let trimmed = stderr.trimmingCharacters(in: .whitespacesAndNewlines)
            return trimmed.isEmpty ? "brim-cli exited with status \(code)" : trimmed
        case .timedOut(let seconds):
            return "brim-cli timed out after \(seconds)s"
        case .decodeFailed(let detail):
            return "Failed to parse brim-cli output: \(detail)"
        case .launchFailed(let detail):
            return "Failed to launch brim-cli: \(detail)"
        }
    }
}

public struct NotchMenuSummary: Equatable, Sendable, Identifiable {
    public let provider: ProviderID
    public let shortCode: String
    public let percentText: String
    public let health: QuotaHealth

    public var id: ProviderID { provider }
}

private final class DataBufferBox: @unchecked Sendable {
    private let lock = NSLock()
    private var storage = Data()

    func set(_ data: Data) {
        lock.lock()
        storage = data
        lock.unlock()
    }

    func get() -> Data {
        lock.lock()
        defer { lock.unlock() }
        return storage
    }
}

private final class FlagBox: @unchecked Sendable {
    private let lock = NSLock()
    private var flag = false

    func set() {
        lock.lock()
        flag = true
        lock.unlock()
    }

    func get() -> Bool {
        lock.lock()
        defer { lock.unlock() }
        return flag
    }
}

public struct CoreBridge: Sendable {
    public let explicitCLIPath: String?

    public init(explicitCLIPath: String? = nil) {
        self.explicitCLIPath = explicitCLIPath
    }

    public static func candidateCLIPaths(
        explicitCLIPath: String? = nil,
        bundleURL: URL = Bundle.main.bundleURL,
        executableURL: URL? = Bundle.main.executableURL,
        homeDirectory: URL = FileManager.default.homeDirectoryForCurrentUser,
        environment: [String: String] = ProcessInfo.processInfo.environment
    ) -> [URL] {
        var candidates: [URL] = []

        if let explicitCLIPath, !explicitCLIPath.isEmpty {
            candidates.append(URL(fileURLWithPath: explicitCLIPath))
        }
        if let envPath = environment["BRIM_CLI_PATH"], !envPath.isEmpty {
            candidates.append(URL(fileURLWithPath: envPath))
        }

        // 1. Inside Brim.app/Contents/MacOS/brim-cli
        candidates.append(
            bundleURL
                .appendingPathComponent("Contents", isDirectory: true)
                .appendingPathComponent("MacOS", isDirectory: true)
                .appendingPathComponent("brim-cli", isDirectory: false)
        )

        // 2. Sibling of executable (e.g. .build/release/brim-cli or Contents/MacOS/brim-cli)
        if let execDir = executableURL?.deletingLastPathComponent() {
            candidates.append(execDir.appendingPathComponent("brim-cli", isDirectory: false))
        }

        // 3. Standard user & system bin directories
        candidates.append(
            homeDirectory
                .appendingPathComponent(".local", isDirectory: true)
                .appendingPathComponent("bin", isDirectory: true)
                .appendingPathComponent("brim-cli", isDirectory: false)
        )
        candidates.append(URL(fileURLWithPath: "/usr/local/bin/brim-cli"))
        candidates.append(URL(fileURLWithPath: "/opt/homebrew/bin/brim-cli"))

        // 4. Dev cargo target outputs relative to CWD or executable
        let cwd = URL(fileURLWithPath: FileManager.default.currentDirectoryPath, isDirectory: true)
        for base in [cwd, cwd.deletingLastPathComponent()] {
            candidates.append(base.appendingPathComponent("target/release/brim-cli"))
            candidates.append(base.appendingPathComponent("target/debug/brim-cli"))
        }

        // Deduplicate preserving priority order
        var seen = Set<String>()
        return candidates.filter { seen.insert($0.standardizedFileURL.path).inserted }
    }

    public func resolveCLIURL() throws -> URL {
        let fm = FileManager.default
        let candidates = Self.candidateCLIPaths(explicitCLIPath: explicitCLIPath)
        for url in candidates {
            let path = url.standardizedFileURL.path
            if fm.isExecutableFile(atPath: path) {
                return url
            }
        }
        throw CoreBridgeError.cliNotFound(searchedPaths: candidates.map { $0.path })
    }

    public func fetchSnapshot() async throws -> SnapshotResponse {
        let data = try await runCLI(arguments: ["snapshot", "--json"], timeoutSeconds: 25)
        do {
            return try BrimJSONCoding.makeDecoder().decode(SnapshotResponse.self, from: data)
        } catch {
            throw CoreBridgeError.decodeFailed(error.localizedDescription)
        }
    }

    public func fetchProviders() async throws -> [ProviderDescriptor] {
        let data = try await runCLI(arguments: ["providers", "--json"], timeoutSeconds: 15)
        do {
            return try BrimJSONCoding.makeDecoder().decode([ProviderDescriptor].self, from: data)
        } catch {
            throw CoreBridgeError.decodeFailed(error.localizedDescription)
        }
    }

    public func fetchConfig() async throws -> AppConfig {
        let data = try await runCLI(arguments: ["config", "get", "--json"], timeoutSeconds: 10)
        do {
            return try BrimJSONCoding.makeDecoder().decode(AppConfig.self, from: data)
        } catch {
            throw CoreBridgeError.decodeFailed(error.localizedDescription)
        }
    }

    public func setConfig(key: String, value: String) async throws -> AppConfig {
        let data = try await runCLI(arguments: ["config", "set", key, value], timeoutSeconds: 10)
        do {
            return try BrimJSONCoding.makeDecoder().decode(AppConfig.self, from: data)
        } catch {
            throw CoreBridgeError.decodeFailed(error.localizedDescription)
        }
    }

    public func toggleProvider(
        slug: String,
        field: ProviderToggleField,
        value: Bool? = nil
    ) async throws -> AppConfig {
        var args = ["config", "toggle-provider", slug, field.rawValue]
        if let value {
            args.append(value ? "true" : "false")
        }
        let data = try await runCLI(arguments: args, timeoutSeconds: 10)
        do {
            return try BrimJSONCoding.makeDecoder().decode(AppConfig.self, from: data)
        } catch {
            throw CoreBridgeError.decodeFailed(error.localizedDescription)
        }
    }

    public func runDoctor() async throws -> DoctorReport {
        let data = try await runCLI(arguments: ["doctor", "--json"], timeoutSeconds: 15)
        do {
            return try BrimJSONCoding.makeDecoder().decode(DoctorReport.self, from: data)
        } catch {
            throw CoreBridgeError.decodeFailed(error.localizedDescription)
        }
    }

    private func runCLI(arguments: [String], timeoutSeconds: Int) async throws -> Data {
        let cliURL = try resolveCLIURL()

        return try await withCheckedThrowingContinuation { continuation in
            DispatchQueue.global(qos: .userInitiated).async {
                let process = Process()
                process.executableURL = cliURL
                process.arguments = arguments

                let stdoutPipe = Pipe()
                let stderrPipe = Pipe()
                process.standardOutput = stdoutPipe
                process.standardError = stderrPipe

                do {
                    try process.run()
                } catch {
                    continuation.resume(
                        throwing: CoreBridgeError.launchFailed(error.localizedDescription)
                    )
                    return
                }

                let timedOut = FlagBox()
                let timeoutItem = DispatchWorkItem {
                    if process.isRunning {
                        timedOut.set()
                        process.terminate()
                    }
                }
                DispatchQueue.global(qos: .utility).asyncAfter(
                    deadline: .now() + .seconds(timeoutSeconds),
                    execute: timeoutItem
                )

                let stdoutBox = DataBufferBox()
                let stderrBox = DataBufferBox()
                let ioGroup = DispatchGroup()

                ioGroup.enter()
                DispatchQueue.global(qos: .userInitiated).async {
                    stdoutBox.set(stdoutPipe.fileHandleForReading.readDataToEndOfFile())
                    ioGroup.leave()
                }

                ioGroup.enter()
                DispatchQueue.global(qos: .userInitiated).async {
                    stderrBox.set(stderrPipe.fileHandleForReading.readDataToEndOfFile())
                    ioGroup.leave()
                }

                ioGroup.wait()
                process.waitUntilExit()
                timeoutItem.cancel()

                if timedOut.get() {
                    continuation.resume(throwing: CoreBridgeError.timedOut(seconds: timeoutSeconds))
                    return
                }

                if process.terminationStatus != 0 {
                    let stderrStr = String(data: stderrBox.get(), encoding: .utf8) ?? ""
                    continuation.resume(
                        throwing: CoreBridgeError.nonZeroExit(
                            code: process.terminationStatus,
                            stderr: stderrStr
                        )
                    )
                    return
                }

                continuation.resume(returning: stdoutBox.get())
            }
        }
    }
}

@MainActor
public final class BrimStore: ObservableObject {
    @Published public private(set) var config: AppConfig = .default
    @Published public private(set) var snapshots: [ProviderSnapshot] = []
    @Published public private(set) var providers: [ProviderDescriptor] = Self.fallbackDescriptors(from: .default)
    @Published public private(set) var lastGeneratedAt: Date?
    @Published public private(set) var doctorReport: DoctorReport?
    @Published public private(set) var isRefreshing: Bool = false
    @Published public private(set) var isMutatingConfig: Bool = false
    @Published public private(set) var lastError: String?
    @Published public private(set) var cliAvailable: Bool = true
    @Published public private(set) var resolvedCLIPath: String?
    @Published public var activeTab: BrimTab = .overview
    @Published public private(set) var selectedAccountIndices: [ProviderID: Int] = [:]

    public var onConfigUpdated: ((AppConfig) -> Void)?
    public var onSnapshotsUpdated: (() -> Void)?

    private let bridge: CoreBridge

    public init(bridge: CoreBridge = CoreBridge()) {
        self.bridge = bridge
        self.resolvedCLIPath = try? bridge.resolveCLIURL().path
        self.cliAvailable = resolvedCLIPath != nil
    }

    public func bootstrap() async {
        await refreshConfigAndProviders()
        await refreshSnapshots()
    }

    public func refreshConfigAndProviders() async {
        do {
            let loadedConfig = try await bridge.fetchConfig()
            config = loadedConfig
            providers = try await bridge.fetchProviders()
            cliAvailable = true
            resolvedCLIPath = try? bridge.resolveCLIURL().path
            lastError = nil
            onConfigUpdated?(loadedConfig)
        } catch {
            cliAvailable = (try? bridge.resolveCLIURL()) != nil
            lastError = error.localizedDescription
        }
    }

    public func refreshSnapshots() async {
        guard !isRefreshing else { return }
        isRefreshing = true
        defer { isRefreshing = false }

        do {
            let response = try await bridge.fetchSnapshot()
            config = response.config
            snapshots = response.snapshots
            lastGeneratedAt = response.generatedAt
            cliAvailable = true
            resolvedCLIPath = try? bridge.resolveCLIURL().path
            lastError = nil
            syncProviderFlagsFromConfig()

            if let list = try? await bridge.fetchProviders() {
                providers = list
            }
            onConfigUpdated?(response.config)
            onSnapshotsUpdated?()
        } catch {
            // Preserve last good cached snapshots on failure!
            cliAvailable = (try? bridge.resolveCLIURL()) != nil
            lastError = error.localizedDescription
            onSnapshotsUpdated?()
        }
    }

    public func setNumberMode(_ mode: NumberMode) async {
        await applyConfigMutation(key: "number_mode", value: mode.rawValue) { cfg in
            cfg.numberMode = mode
        }
    }

    public func setTheme(_ theme: ThemeMode) async {
        await applyConfigMutation(key: "theme", value: theme.rawValue) { cfg in
            cfg.theme = theme
        }
    }

    public func setPlacement(_ placement: NotchPlacement) async {
        await applyConfigMutation(key: "placement", value: placement.rawValue) { cfg in
            cfg.placement = placement
        }
    }

    public func setRefreshMinutes(_ minutes: Int) async {
        await applyConfigMutation(key: "refresh_minutes", value: "\(minutes)") { cfg in
            cfg.refreshMinutes = minutes
        }
    }

    public func setHoverToExpand(_ enabled: Bool) async {
        await applyConfigMutation(key: "hover_to_expand", value: enabled ? "true" : "false") { cfg in
            cfg.hoverToExpand = enabled
        }
    }

    public func setHideInFullscreen(_ enabled: Bool) async {
        await applyConfigMutation(key: "hide_in_fullscreen", value: enabled ? "true" : "false") { cfg in
            cfg.hideInFullscreen = enabled
        }
    }

    public func setLaunchAtLogin(_ enabled: Bool) async {
        do {
            try LaunchAgentManager.sync(enabled: enabled)
        } catch {
            lastError = error.localizedDescription
        }
        await applyConfigMutation(key: "launch_at_login", value: enabled ? "true" : "false") { cfg in
            cfg.launchAtLogin = enabled
        }
    }

    public func setNineRouterURL(_ url: String) async {
        let trimmed = url.trimmingCharacters(in: .whitespacesAndNewlines)
        guard trimmed.hasPrefix("http://") || trimmed.hasPrefix("https://") else {
            lastError = "9Router URL must start with http:// or https://"
            return
        }
        await applyConfigMutation(key: "nine_router_url", value: trimmed) { cfg in
            cfg.nineRouterUrl = trimmed
        }
    }

    public func toggleProvider(slug: String, field: ProviderToggleField, value: Bool) async {
        let previousConfig = config
        isMutatingConfig = true
        defer { isMutatingConfig = false }

        // Optimistic update
        var updated = config
        if let idx = updated.providers.firstIndex(where: { $0.id.slug == slug }) {
            switch field {
            case .enabled:
                updated.providers[idx].enabled = value
            case .notch:
                updated.providers[idx].showInNotch = value
            }
        }
        config = updated
        syncProviderFlagsFromConfig()
        onConfigUpdated?(updated)

        do {
            let authoritative = try await bridge.toggleProvider(
                slug: slug,
                field: field,
                value: value
            )
            config = authoritative
            syncProviderFlagsFromConfig()
            lastError = nil
            onConfigUpdated?(authoritative)
            if field == .enabled {
                await refreshSnapshots()
            } else {
                onSnapshotsUpdated?()
            }
        } catch {
            config = previousConfig
            syncProviderFlagsFromConfig()
            lastError = error.localizedDescription
            onConfigUpdated?(previousConfig)
        }
    }

    public func runDoctor() async {
        do {
            doctorReport = try await bridge.runDoctor()
            lastError = nil
        } catch {
            lastError = error.localizedDescription
        }
    }

    public func selectAccount(provider: ProviderID, index: Int) {
        selectedAccountIndices[provider] = index
    }

    public func activeAccount(for snapshot: ProviderSnapshot) -> AccountSnapshot? {
        if let chosen = selectedAccountIndices[snapshot.provider],
           snapshot.accounts.indices.contains(chosen)
        {
            return snapshot.accounts[chosen]
        }
        return snapshot.activeAccount
    }

    public func notchMenuSummaries(limit: Int = 3) -> [NotchMenuSummary] {
        var result: [NotchMenuSummary] = []
        let mode = config.numberMode

        for pref in config.providers where pref.enabled && pref.showInNotch {
            guard let snap = snapshots.first(where: { $0.provider == pref.id }),
                  let account = activeAccount(for: snap)
            else {
                continue
            }

            let primaryWindow: QuotaWindow? = pref.pinnedWindows
                .compactMap { kind in account.windows.first(where: { $0.kind == kind }) }
                .first ?? account.windows.first

            guard let window = primaryWindow else { continue }
            let pct = Int(window.displayPercent(mode: mode).rounded())
            result.append(
                NotchMenuSummary(
                    provider: pref.id,
                    shortCode: pref.id.shortCode,
                    percentText: "\(pct)%",
                    health: window.health
                )
            )
            if result.count >= limit {
                break
            }
        }
        return result
    }

    private func applyConfigMutation(
        key: String,
        value: String,
        optimisticUpdate: (inout AppConfig) -> Void
    ) async {
        let previous = config
        isMutatingConfig = true
        defer { isMutatingConfig = false }

        var draft = config
        optimisticUpdate(&draft)
        config = draft
        syncProviderFlagsFromConfig()
        onConfigUpdated?(draft)
        onSnapshotsUpdated?()

        do {
            let authoritative = try await bridge.setConfig(key: key, value: value)
            config = authoritative
            syncProviderFlagsFromConfig()
            lastError = nil
            onConfigUpdated?(authoritative)
            onSnapshotsUpdated?()
        } catch {
            config = previous
            syncProviderFlagsFromConfig()
            lastError = error.localizedDescription
            onConfigUpdated?(previous)
            onSnapshotsUpdated?()
        }
    }

    private func syncProviderFlagsFromConfig() {
        var updated = providers
        for idx in updated.indices {
            let pref = config.providerPref(for: updated[idx].id)
            updated[idx].enabled = pref.enabled
            updated[idx].showInNotch = pref.showInNotch
            updated[idx].pinnedWindows = pref.pinnedWindows
        }
        providers = updated
    }

    private static func fallbackDescriptors(from cfg: AppConfig) -> [ProviderDescriptor] {
        ProviderID.allCases.map { id in
            let pref = cfg.providerPref(for: id)
            return ProviderDescriptor(
                id: id,
                slug: id.slug,
                displayName: id.displayName,
                shortCode: id.shortCode,
                subtitleHint: id.subtitleHint,
                enabled: pref.enabled,
                showInNotch: pref.showInNotch,
                pinnedWindows: pref.pinnedWindows,
                authDetected: false,
                supportedWindows: id.supportedWindows
            )
        }
    }
}
