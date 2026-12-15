import StatsBridge
import StatsKit

@MainActor
struct Meters {
    let cpu: ReadingModel<CpuLoad>
    let memory: ReadingModel<MemoryLoad>
    let network: ReadingModel<NetworkLoad>
    let disk: ReadingModel<DiskLoad>
    let battery: ReadingModel<BatteryLoad>
    let hasBattery: Bool

    static func start() -> Meters {
        let cpuMonitor = CpuMonitor()
        let memoryMonitor = MemoryMonitor()
        let networkMonitor = NetworkMonitor()
        let diskMonitor = DiskMonitor()
        let batteryMonitor = BatteryMonitor()
        return Meters(
            cpu: ReadingModel(read: cpuMonitor.readLoad),
            memory: ReadingModel(read: memoryMonitor.readLoad),
            network: ReadingModel(read: networkMonitor.readLoad),
            disk: ReadingModel(read: diskMonitor.readLoad),
            battery: ReadingModel(read: batteryMonitor.readLoad),
            hasBattery: (try? batteryMonitor.readLoad()) != nil
        )
    }

    func refresh() {
        cpu.refresh()
        memory.refresh()
        network.refresh()
        disk.refresh()
        battery.refresh()
    }
}
