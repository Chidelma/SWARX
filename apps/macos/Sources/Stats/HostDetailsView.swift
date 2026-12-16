import StatsBridge
import StatsKit
import SwiftUI

struct HostDetailsView: View {
    private static let spacing: CGFloat = 10
    private static let separator = " \u{00B7} "
    let overview: HostOverview

    var body: some View {
        HStack(spacing: Self.spacing) {
            Image(systemName: MeterSymbol.computer)
                .font(.title)
                .foregroundStyle(.secondary)
            VStack(alignment: .leading) {
                Text(ComputerName.current(fallback: overview.model))
                    .font(.headline)
                Text(summary)
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
        }
    }

    private var summary: String {
        [overview.model, StatsText.coreCount(overview.processorCountText), overview.memoryText]
            .joined(separator: Self.separator)
    }
}
