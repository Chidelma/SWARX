public struct SystemSnapshot: Equatable, Sendable {
    public static let preview = SystemSnapshot(rows: [
        SnapshotRow(title: StatsText.cpu, valueText: "23%", fraction: 0.23),
        SnapshotRow(title: StatsText.memory, valueText: "61%", fraction: 0.61),
        SnapshotRow(title: StatsText.disk, valueText: "48%", fraction: 0.48),
        SnapshotRow(title: StatsText.battery, valueText: "87%", fraction: 0.87),
        SnapshotRow(title: StatsText.gpu, valueText: "9%", fraction: 0.09),
    ])

    public let rows: [SnapshotRow]

    public init(rows: [SnapshotRow]) {
        self.rows = rows
    }

    public func limited(to count: Int) -> SystemSnapshot {
        SystemSnapshot(rows: Array(rows.prefix(count)))
    }
}
