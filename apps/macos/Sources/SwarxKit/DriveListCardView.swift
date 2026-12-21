import SwarxBridge
import SwiftUI

public struct DriveListCardView: View {
    private static var spacing: CGFloat { 8 }
    private static var rowSpacing: CGFloat { 12 }
    private static var columnSpacing: CGFloat { 24 }
    private static var columnCount: Int { 2 }
    private static var lineSpacing: CGFloat { 4 }
    private static var barHeight: CGFloat { 5 }
    private static var markGap: CGFloat { 2 }
    private let list: DriveList

    public init(list: DriveList) {
        self.list = list
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: Self.spacing) {
            Label(SwarxText.drives, systemImage: MeterSymbol.drives)
                .font(.subheadline)
                .foregroundStyle(.secondary)
            Grid(alignment: .topLeading, horizontalSpacing: Self.columnSpacing, verticalSpacing: Self.rowSpacing) {
                ForEach(list.groups, id: \.kind) { group in
                    section(group)
                }
            }
        }
        .cardBackground()
    }

    @ViewBuilder
    private func section(_ group: DriveGroup) -> some View {
        GridRow {
            Text(DriveGroupTitle.text(for: group.kind))
                .font(.caption.weight(.semibold))
                .foregroundStyle(.secondary)
                .gridCellColumns(Self.columnCount)
        }
        ForEach(rowStarts(group.items), id: \.self) { start in
            GridRow {
                ForEach(group.items[start..<rowEnd(start, items: group.items)], id: \.name) { item in
                    row(item)
                }
            }
        }
    }

    private func rowStarts(_ items: [DriveItem]) -> [Int] {
        Array(stride(from: 0, to: items.count, by: Self.columnCount))
    }

    private func rowEnd(_ start: Int, items: [DriveItem]) -> Int {
        min(start + Self.columnCount, items.count)
    }

    private func row(_ item: DriveItem) -> some View {
        VStack(alignment: .leading, spacing: Self.lineSpacing) {
            HStack(alignment: .firstTextBaseline) {
                Text(item.name)
                    .lineLimit(1)
                    .truncationMode(.middle)
                Spacer()
                Text(item.percentText)
                    .monospacedDigit()
                    .fontWeight(.semibold)
                    .foregroundStyle(LevelTint.color(for: LevelScale.level(for: item.fraction)) ?? .primary)
            }
            .font(.callout)
            bar(item)
            if item.hasSpeed {
                HStack {
                    speed(list.readMark, value: item.readText, color: SeriesColor.first)
                    Spacer()
                    speed(list.writeMark, value: item.writeText, color: SeriesColor.second)
                }
                .font(.caption)
            }
        }
        .accessibilityElement(children: .combine)
    }

    private func bar(_ item: DriveItem) -> some View {
        Capsule()
            .fill(.quaternary)
            .frame(height: Self.barHeight)
            .overlay(alignment: .leading) {
                GeometryReader { proxy in
                    Capsule()
                        .fill(LevelTint.color(for: LevelScale.level(for: item.fraction)) ?? .accentColor)
                        .frame(width: proxy.size.width * item.fraction)
                }
            }
    }

    private func speed(_ mark: String, value: String, color: Color) -> some View {
        HStack(spacing: Self.markGap) {
            Text(mark)
                .fontWeight(.semibold)
                .foregroundStyle(color)
            Text(value)
                .monospacedDigit()
        }
    }
}
