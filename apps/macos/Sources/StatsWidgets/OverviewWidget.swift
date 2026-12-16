import StatsKit
import SwiftUI
import WidgetKit

struct OverviewWidget: Widget {
    private static let kind = "com.chidelma.Stats.Overview"
    private static var displayName: String { StatsText.widgetName }
    private static var summary: String { StatsText.widgetSummary }

    var body: some WidgetConfiguration {
        StaticConfiguration(kind: Self.kind, provider: SnapshotProvider()) { entry in
            SnapshotWidgetView(entry: entry)
        }
        .configurationDisplayName(Self.displayName)
        .description(Self.summary)
        .supportedFamilies([.systemSmall, .systemMedium])
    }
}
