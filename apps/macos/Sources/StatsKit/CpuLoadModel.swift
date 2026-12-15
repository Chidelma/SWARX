import OSLog
import Observation
import StatsBridge

@MainActor
@Observable
public final class CpuLoadModel {
    private static let logger = Logger(subsystem: "com.chidelma.Stats", category: "cpu")
    private static let emptyText = "--"
    public private(set) var state: CpuState = .waiting
    @ObservationIgnored private let monitor: any CpuMonitorProtocol

    public init(start: () throws -> any CpuMonitorProtocol) {
        monitor = Self.startMonitor(start)
    }

    public var menuBarText: String {
        Self.menuBarText(for: state)
    }

    public func refresh() {
        state = readState()
    }

    private func readState() -> CpuState {
        do {
            return .loaded(try monitor.readLoad())
        } catch {
            return .failed(BridgeErrorText.message(for: error))
        }
    }

    private static func startMonitor(_ start: () throws -> any CpuMonitorProtocol) -> any CpuMonitorProtocol {
        do {
            return try start()
        } catch {
            let message = BridgeErrorText.message(for: error)
            logger.error("Could not start the CPU monitor: \(message, privacy: .public)")
            return UnavailableCpuMonitor(message: message)
        }
    }

    private static func menuBarText(for state: CpuState) -> String {
        switch state {
        case .loaded(let load):
            return load.totalText
        case .waiting, .failed:
            return emptyText
        }
    }
}
