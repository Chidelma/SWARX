import Foundation
import Observation
import SwarxBridge

@MainActor
@Observable
public final class UpdateModel {
    private static let oneDay: Duration = .seconds(24 * 60 * 60)
    public private(set) var state: UpdateState = .idle
    @ObservationIgnored private let service = UpdateService()
    @ObservationIgnored private let network: any UpdateNetwork
    @ObservationIgnored private let currentVersion: String
    @ObservationIgnored private let folder: URL
    @ObservationIgnored private let openFile: @MainActor (URL) -> Void
    @ObservationIgnored private var dailyTask: Task<Void, Never>?

    public init(
        network: any UpdateNetwork, currentVersion: String, folder: URL,
        openFile: @escaping @MainActor (URL) -> Void
    ) {
        self.network = network
        self.currentVersion = currentVersion
        self.folder = folder
        self.openFile = openFile
    }

    public func check() async {
        state = .checking
        state = await checkedState()
    }

    public func install() async {
        state = await installedState(from: state)
    }

    public func setDaily(_ enabled: Bool) {
        dailyTask?.cancel()
        dailyTask = dailyLoop(enabled)
    }

    private func dailyLoop(_ enabled: Bool) -> Task<Void, Never>? {
        guard enabled else {
            return nil
        }
        return Task { [weak self] in
            await self?.checkEveryDay()
        }
    }

    private func checkEveryDay() async {
        while !Task.isCancelled {
            await check()
            try? await Task.sleep(for: Self.oneDay)
        }
    }

    private func checkedState() async -> UpdateState {
        do {
            let answer = try await network.text(from: Self.url(service.latestReleaseUrl()))
            let offer = try service.offer(answer: answer, currentVersion: currentVersion)
            return Self.state(for: offer)
        } catch {
            return .failed(BridgeErrorText.message(for: error))
        }
    }

    private func installedState(from current: UpdateState) async -> UpdateState {
        guard let offer = current.offer else {
            return current
        }
        state = .downloading(offer)
        return await openedState(offer)
    }

    private func openedState(_ offer: AvailableUpdate) async -> UpdateState {
        do {
            openFile(try await verifiedPackage(offer))
            return .installerOpened(offer.latestText)
        } catch {
            return .failed(BridgeErrorText.message(for: error))
        }
    }

    private func verifiedPackage(_ offer: AvailableUpdate) async throws -> URL {
        let checksums = try await network.text(from: Self.url(offer.checksumsUrl))
        let download = try await network.file(from: Self.url(offer.packageUrl))
        let package = folder.appending(path: offer.packageName)
        try Self.move(download, to: package)
        let matches = try service.packageMatches(
            path: package.path(percentEncoded: false), checksums: checksums,
            packageName: offer.packageName)
        try Self.requireMatch(matches, package)
        return package
    }

    private static func state(for offer: AvailableUpdate) -> UpdateState {
        offer.isNewer ? .available(offer) : .current(offer.latestText)
    }

    private static func url(_ text: String) throws -> URL {
        guard let url = URL(string: text) else {
            throw UpdateFailure.badAddress(text)
        }
        return url
    }

    private static func move(_ download: URL, to package: URL) throws {
        let files = FileManager.default
        try files.createDirectory(
            at: package.deletingLastPathComponent(), withIntermediateDirectories: true)
        try? files.removeItem(at: package)
        try files.moveItem(at: download, to: package)
    }

    private static func requireMatch(_ matches: Bool, _ package: URL) throws {
        guard matches else {
            try? FileManager.default.removeItem(at: package)
            throw UpdateFailure.checksumMismatch
        }
    }
}
