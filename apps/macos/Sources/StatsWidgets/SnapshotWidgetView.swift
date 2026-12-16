import StatsKit
import SwiftUI
import WidgetKit

struct SnapshotWidgetView: View {
    private static var spacing: CGFloat { 8 }
    private static let smallRowCount = 4
    private static let mediumRowCount = 6
    @Environment(\.widgetFamily) private var family
    let entry: SnapshotEntry

    var body: some View {
        VStack(alignment: .leading, spacing: Self.spacing) {
            Text(StatsText.updated(entry.date.formatted(date: .omitted, time: .shortened)))
                .font(.caption2)
                .foregroundStyle(.secondary)
            SnapshotView(snapshot: entry.snapshot.limited(to: rowCount), columns: columnCount)
        }
        .containerBackground(.fill.tertiary, for: .widget)
    }

    private var isMedium: Bool {
        family == .systemMedium
    }

    private var rowCount: Int {
        isMedium ? Self.mediumRowCount : Self.smallRowCount
    }

    private var columnCount: Int {
        isMedium ? 2 : 1
    }
}
