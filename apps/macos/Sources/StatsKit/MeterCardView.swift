import StatsBridge
import SwiftUI

public struct MeterCardView<Value: MeterReading>: View {
    private static var spacing: CGFloat { 8 }
    private static var detailSpacing: CGFloat { 4 }
    private let title: String
    private let symbol: String
    private let detailNames: [String]
    private let model: ReadingModel<Value>

    public init(title: String, symbol: String, detailNames: [String], model: ReadingModel<Value>) {
        self.title = title
        self.symbol = symbol
        self.detailNames = detailNames
        self.model = model
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: Self.spacing) {
            header
            HistoryGraphView(points: model.graphPoints, color: graphColor)
            content
        }
        .cardBackground()
    }

    private var header: some View {
        HStack(alignment: .firstTextBaseline) {
            Label(title, systemImage: symbol)
                .font(.subheadline)
                .foregroundStyle(.secondary)
            Spacer()
            Text(model.menuBarText)
                .font(.title3.weight(.semibold))
                .monospacedDigit()
                .foregroundStyle(valueColor)
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(StatsText.meterUse(title))
        .accessibilityValue(model.menuBarText)
    }

    private var tint: Color? {
        LevelTint.color(for: model.level)
    }

    private var valueColor: Color {
        tint ?? .primary
    }

    private var graphColor: Color {
        tint ?? .accentColor
    }

    @ViewBuilder
    private var content: some View {
        switch model.state {
        case .loaded(let value):
            details(value)
        case .failed(let message):
            Text(message)
                .font(.caption)
                .foregroundStyle(.secondary)
        case .waiting:
            EmptyView()
        }
    }

    private func details(_ value: Value) -> some View {
        VStack(alignment: .leading, spacing: Self.detailSpacing) {
            if !value.barFractions.isEmpty {
                CoreBarsView(fractions: value.barFractions)
            }
            ForEach(Array(zip(detailNames, value.detailValues)), id: \.0) { name, detail in
                LabeledContent {
                    Text(detail)
                        .monospacedDigit()
                } label: {
                    Text(name)
                        .foregroundStyle(.secondary)
                }
            }
        }
        .font(.caption)
        .labeledContentStyle(SpreadLabeledContentStyle())
    }
}
