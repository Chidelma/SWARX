import StatsKit
import SwiftUI

struct MeterSectionView<Value: MeterReading>: View {
    private static var spacing: CGFloat { 8 }
    private static var graphHeight: CGFloat { 28 }
    private static var graphOpacity: Double { 0.45 }
    let title: String
    let detailNames: [String]
    let model: ReadingModel<Value>

    var body: some View {
        VStack(alignment: .leading, spacing: Self.spacing) {
            LabeledContent {
                Text(model.menuBarText)
                    .monospacedDigit()
            } label: {
                Text(title)
                    .font(.headline)
            }
            details
        }
    }

    @ViewBuilder
    private var details: some View {
        switch model.state {
        case .loaded(let value):
            readingDetails(value)
        case .failed(let message):
            Text(message)
                .foregroundStyle(.secondary)
        case .waiting:
            ProgressView(value: 0)
        }
    }

    private func readingDetails(_ value: Value) -> some View {
        VStack(alignment: .leading, spacing: Self.spacing) {
            ProgressView(value: value.fraction)
                .accessibilityLabel(StatsText.meterUse(title))
                .accessibilityValue(value.headlineText)
            HistoryGraphShape(points: model.graphPoints)
                .fill(Color.accentColor.opacity(Self.graphOpacity))
                .frame(height: Self.graphHeight)
                .accessibilityHidden(true)
            if !value.barFractions.isEmpty {
                CoreBarsView(fractions: value.barFractions)
            }
            ForEach(Array(zip(detailNames, value.detailValues)), id: \.0) { name, detail in
                LabeledContent(name, value: detail)
                    .monospacedDigit()
            }
        }
    }
}
