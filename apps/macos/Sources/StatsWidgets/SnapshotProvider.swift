import StatsKit
import WidgetKit

struct SnapshotProvider: TimelineProvider {
    private static let refreshInterval: TimeInterval = 15 * 60
    private static let sampleTime = Duration.milliseconds(500)

    func placeholder(in context: Context) -> SnapshotEntry {
        SnapshotEntry(date: .now, snapshot: .preview)
    }

    func getSnapshot(in context: Context, completion: @escaping @Sendable (SnapshotEntry) -> Void) {
        Task {
            completion(await Self.readEntry())
        }
    }

    func getTimeline(in context: Context, completion: @escaping @Sendable (Timeline<SnapshotEntry>) -> Void) {
        Task {
            completion(Self.timeline(for: await Self.readEntry()))
        }
    }

    private static func timeline(for entry: SnapshotEntry) -> Timeline<SnapshotEntry> {
        Timeline(entries: [entry], policy: .after(entry.date.addingTimeInterval(refreshInterval)))
    }

    private static func readEntry() async -> SnapshotEntry {
        let reader = SnapshotReader.live()
        try? await Task.sleep(for: sampleTime)
        return SnapshotEntry(date: .now, snapshot: reader.read())
    }
}
