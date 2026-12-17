public struct SystemSnapshot: Equatable, Sendable {
    public static let preview = SystemSnapshot(rows: [
        SnapshotRow(title: SwarxText.cpu, valueText: "23%", fraction: 0.23),
        SnapshotRow(title: SwarxText.memory, valueText: "61%", fraction: 0.61),
        SnapshotRow(title: SwarxText.disk, valueText: "48%", fraction: 0.48),
        SnapshotRow(title: SwarxText.battery, valueText: "87%", fraction: 0.87),
        SnapshotRow(title: SwarxText.gpu, valueText: "9%", fraction: 0.09),
    ])

    public let rows: [SnapshotRow]

    public init(rows: [SnapshotRow]) {
        self.rows = rows
    }

    public func limited(to count: Int) -> SystemSnapshot {
        SystemSnapshot(rows: Array(rows.prefix(count)))
    }
}
