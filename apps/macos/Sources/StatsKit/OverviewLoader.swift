import OSLog
import StatsBridge

public final class OverviewLoader {
    private static let logger = Logger(subsystem: "com.chidelma.Stats", category: "overview")
    private let service: any HostServiceProtocol

    public init(service: any HostServiceProtocol) {
        self.service = service
    }

    public func load() -> OverviewState {
        readState()
    }

    private func readState() -> OverviewState {
        do {
            return .loaded(try service.readOverview())
        } catch {
            return failed(BridgeErrorText.message(for: error))
        }
    }

    private func failed(_ message: String) -> OverviewState {
        Self.logger.error("Could not read the host overview: \(message, privacy: .public)")
        return .failed(message)
    }
}
