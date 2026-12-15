import StatsBridge
import StatsKit
import SwiftUI

struct CpuSectionView: View {
    private static let spacing: CGFloat = 8
    private static let emptyValue = "--"
    let model: CpuLoadModel

    var body: some View {
        VStack(alignment: .leading, spacing: Self.spacing) {
            LabeledContent {
                Text(model.menuBarText)
                    .monospacedDigit()
            } label: {
                Text("CPU")
                    .font(.headline)
            }
            details
        }
    }

    @ViewBuilder
    private var details: some View {
        switch model.state {
        case .loaded(let load):
            loadDetails(load)
        case .failed(let message):
            Text(message)
                .foregroundStyle(.secondary)
        case .waiting:
            ProgressView(value: 0)
        }
    }

    private func loadDetails(_ load: CpuLoad) -> some View {
        VStack(alignment: .leading, spacing: Self.spacing) {
            ProgressView(value: load.totalFraction)
                .accessibilityLabel("CPU use")
                .accessibilityValue(load.totalText)
            LabeledContent("User", value: load.userText)
                .monospacedDigit()
            LabeledContent("System", value: load.systemText)
                .monospacedDigit()
        }
    }
}
