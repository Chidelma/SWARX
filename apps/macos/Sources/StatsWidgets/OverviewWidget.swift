import SwiftUI
import WidgetKit

struct OverviewWidget: Widget {
    private static let kind = "com.chidelma.Stats.Overview"
    private static let displayName = "System Overview"
    private static let summary = "CPU, memory, disk, battery and GPU use."

    var body: some WidgetConfiguration {
        StaticConfiguration(kind: Self.kind, provider: SnapshotProvider()) { entry in
            SnapshotWidgetView(entry: entry)
        }
        .configurationDisplayName(Self.displayName)
        .description(Self.summary)
        .supportedFamilies([.systemSmall, .systemMedium])
    }
}
