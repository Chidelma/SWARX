import StatsBridge
import StatsKit
import SwiftUI

struct HostDetailsView: View {
    private static let spacing: CGFloat = 8
    let overview: HostOverview

    var body: some View {
        VStack(alignment: .leading, spacing: Self.spacing) {
            Text(overview.model)
                .font(.headline)
            LabeledContent(StatsText.processorCores, value: overview.processorCountText)
            LabeledContent(StatsText.memory, value: overview.memoryText)
        }
    }
}
