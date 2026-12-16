import SwiftUI

public struct SnapshotView: View {
    private static var rowSpacing: CGFloat { 8 }
    private static var columnSpacing: CGFloat { 14 }
    private static var emptyText: String { StatsText.noReadingsYet }
    private let snapshot: SystemSnapshot
    private let columns: Int

    public init(snapshot: SystemSnapshot, columns: Int) {
        self.snapshot = snapshot
        self.columns = columns
    }

    public var body: some View {
        content
    }

    @ViewBuilder
    private var content: some View {
        if snapshot.rows.isEmpty {
            Text(Self.emptyText)
                .font(.caption)
                .foregroundStyle(.secondary)
        } else {
            rowGrid
        }
    }

    private var rowGrid: some View {
        LazyVGrid(columns: gridColumns, alignment: .leading, spacing: Self.rowSpacing) {
            ForEach(snapshot.rows) { row in
                SnapshotRowView(row: row)
            }
        }
    }

    private var gridColumns: [GridItem] {
        Array(repeating: GridItem(.flexible(), spacing: Self.columnSpacing), count: columns)
    }
}
