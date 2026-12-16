import SwiftUI

struct SnapshotRowView: View {
    private static var barHeight: CGFloat { 4 }
    private static var lineSpacing: CGFloat { 3 }
    private static var valueGap: CGFloat { 4 }
    let row: SnapshotRow

    var body: some View {
        VStack(alignment: .leading, spacing: Self.lineSpacing) {
            HStack {
                Text(row.title)
                    .foregroundStyle(.secondary)
                Spacer(minLength: Self.valueGap)
                Text(row.valueText)
                    .monospacedDigit()
                    .fontWeight(.semibold)
            }
            .font(.caption)
            bar
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(row.title)
        .accessibilityValue(row.valueText)
    }

    private var bar: some View {
        Capsule()
            .fill(.quaternary)
            .frame(height: Self.barHeight)
            .overlay(alignment: .leading) {
                GeometryReader { proxy in
                    Capsule()
                        .fill(.tint)
                        .frame(width: proxy.size.width * row.fraction)
                }
            }
    }
}
