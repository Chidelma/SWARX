import SwarxKit
import SwiftUI
import WidgetKit

struct OverviewWidget: Widget {
    private static let kind = "com.chidelma.Swarx.Overview"
    private static var displayName: String { SwarxText.widgetName }
    private static var summary: String { SwarxText.widgetSummary }

    var body: some WidgetConfiguration {
        StaticConfiguration(kind: Self.kind, provider: SnapshotProvider()) { entry in
            SnapshotWidgetView(entry: entry)
        }
        .configurationDisplayName(Self.displayName)
        .description(Self.summary)
        .supportedFamilies([.systemSmall, .systemMedium])
    }
}
