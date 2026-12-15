import StatsBridge
import SwiftUI

struct HostDetailsView: View {
    private static let spacing: CGFloat = 8
    let overview: HostOverview

    var body: some View {
        VStack(alignment: .leading, spacing: Self.spacing) {
            Text(overview.model)
                .font(.headline)
            LabeledContent("Processor cores", value: overview.processorCountText)
            LabeledContent("Memory", value: overview.memoryText)
        }
    }
}
