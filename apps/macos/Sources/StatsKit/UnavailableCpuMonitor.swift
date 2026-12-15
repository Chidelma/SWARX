import StatsBridge

final class UnavailableCpuMonitor: CpuMonitorProtocol {
    private let message: String

    init(message: String) {
        self.message = message
    }

    func readLoad() throws -> CpuLoad {
        throw BridgeError.Probe(message: message)
    }
}
