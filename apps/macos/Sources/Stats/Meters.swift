import StatsBridge
import StatsKit

@MainActor
struct Meters {
    let cpu: ReadingModel<CpuLoad>
    let memory: ReadingModel<MemoryLoad>
    let network: ReadingModel<NetworkLoad>

    static func start() -> Meters {
        let cpuMonitor = CpuMonitor()
        let memoryMonitor = MemoryMonitor()
        let networkMonitor = NetworkMonitor()
        return Meters(
            cpu: ReadingModel(read: cpuMonitor.readLoad),
            memory: ReadingModel(read: memoryMonitor.readLoad),
            network: ReadingModel(read: networkMonitor.readLoad)
        )
    }

    func refresh() {
        cpu.refresh()
        memory.refresh()
        network.refresh()
    }
}
