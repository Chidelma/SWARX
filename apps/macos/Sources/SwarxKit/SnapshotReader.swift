import SwarxBridge

public struct SnapshotReader {
    private let sources: [SnapshotSource]

    public init(sources: [SnapshotSource]) {
        self.sources = sources
    }

    public static func live() -> SnapshotReader {
        let cpu = CpuMonitor()
        let memory = MemoryMonitor()
        let disk = DiskMonitor()
        let battery = BatteryMonitor()
        let gpu = GpuMonitor()
        return SnapshotReader(sources: [
            SnapshotSource(title: SwarxText.cpu, read: { try cpu.readLoad() }),
            SnapshotSource(title: SwarxText.memory, read: { try memory.readLoad() }),
            SnapshotSource(title: SwarxText.disk, read: { try disk.readLoad() }),
            SnapshotSource(title: SwarxText.battery, read: { try battery.readLoad() }),
            SnapshotSource(title: SwarxText.gpu, read: { try gpu.readLoad() }),
        ])
    }

    public func read() -> SystemSnapshot {
        SystemSnapshot(rows: sources.compactMap(Self.row))
    }

    private static func row(for source: SnapshotSource) -> SnapshotRow? {
        guard let value = try? source.read() else {
            return nil
        }
        return SnapshotRow(title: source.title, valueText: value.headlineText, fraction: value.fraction)
    }
}
