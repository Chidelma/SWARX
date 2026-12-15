import StatsBridge

final class FixedCpuMonitor: CpuMonitorProtocol {
    private let load: CpuLoad

    init(load: CpuLoad) {
        self.load = load
    }

    func readLoad() throws -> CpuLoad {
        load
    }
}
