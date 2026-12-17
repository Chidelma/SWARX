import SwarxBridge
import SwiftUI

public struct DriveListCardView: View {
    private static var spacing: CGFloat { 8 }
    private static var rowSpacing: CGFloat { 12 }
    private static var lineSpacing: CGFloat { 4 }
    private static var barHeight: CGFloat { 5 }
    private static var dotSize: CGFloat { 7 }
    private let list: DriveList

    public init(list: DriveList) {
        self.list = list
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: Self.spacing) {
            Label(SwarxText.drives, systemImage: MeterSymbol.drives)
                .font(.subheadline)
                .foregroundStyle(.secondary)
            VStack(alignment: .leading, spacing: Self.rowSpacing) {
                ForEach(list.items, id: \.name) { item in
                    row(item)
                }
            }
        }
        .cardBackground()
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
            HStack {
                speed(SwarxText.read, value: item.readText, color: SeriesColor.first)
                Spacer()
                speed(SwarxText.write, value: item.writeText, color: SeriesColor.second)
            }
            .font(.caption)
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

    private func speed(_ name: String, value: String, color: Color) -> some View {
        HStack(spacing: Self.lineSpacing) {
            Circle()
                .fill(color)
                .frame(width: Self.dotSize, height: Self.dotSize)
            Text(name)
                .foregroundStyle(.secondary)
            Text(value)
                .monospacedDigit()
        }
    }
}
