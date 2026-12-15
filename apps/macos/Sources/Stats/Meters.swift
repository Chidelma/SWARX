import StatsBridge
import StatsKit

@MainActor
struct Meters {
    let cpu: ReadingModel<CpuLoad>
    let memory: ReadingModel<MemoryLoad>

    static func start() -> Meters {
        let cpuMonitor = CpuMonitor()
        let memoryMonitor = MemoryMonitor()
        return Meters(
            cpu: ReadingModel(read: cpuMonitor.readLoad),
            memory: ReadingModel(read: memoryMonitor.readLoad)
        )
    }

    func refresh() {
        cpu.refresh()
        memory.refresh()
    }
}
