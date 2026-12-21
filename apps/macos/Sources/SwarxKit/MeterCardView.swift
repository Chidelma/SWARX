import SwarxBridge
import SwiftUI

public struct MeterCardView<Value: MeterReading>: View {
    private static var spacing: CGFloat { 8 }
    private static var detailSpacing: CGFloat { 4 }
    private static var dotSize: CGFloat { 7 }
    private static var wideSpacing: CGFloat { 16 }
    private static var wideDetailWidth: CGFloat { 200 }
    private let title: String
    private let icon: Image
    private let detailNames: [String]
    private let model: ReadingModel<Value>
    private let isWide: Bool

    public init(
        title: String, icon: Image, detailNames: [String], model: ReadingModel<Value>, isWide: Bool = false
    ) {
        self.title = title
        self.icon = icon
        self.detailNames = detailNames
        self.model = model
        self.isWide = isWide
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: Self.spacing) {
            header
            readings
        }
        .cardBackground()
    }

    @ViewBuilder
    private var readings: some View {
        if isWide {
            HStack(alignment: .top, spacing: Self.wideSpacing) {
                graph
                content
                    .frame(width: Self.wideDetailWidth)
            }
        } else {
            graph
            content
        }
    }

    private var header: some View {
        HStack(alignment: .firstTextBaseline) {
            Label {
                Text(title)
            } icon: {
                icon
            }
            .font(.subheadline)
            .foregroundStyle(.secondary)
            Spacer()
            Text(model.menuBarText)
                .font(.title3.weight(.semibold))
                .monospacedDigit()
                .foregroundStyle(valueColor)
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(SwarxText.meterUse(title))
        .accessibilityValue(model.menuBarText)
    }

    @ViewBuilder
    private var graph: some View {
        if let forecast = loadedForecast {
            ForecastGraphView(forecast: forecast, color: graphColor)
        } else {
            HistoryGraphView(points: model.graphPoints, color: graphColor, secondPoints: model.secondGraphPoints)
        }
    }

    private var loadedForecast: ChargeForecast? {
        guard case .loaded(let value) = model.state else {
            return nil
        }
        return value.forecast
    }

    private var tint: Color? {
        LevelTint.color(for: model.level)
    }

    private var valueColor: Color {
        tint ?? .primary
    }

    private var graphColor: Color {
        model.secondGraphPoints.isEmpty ? tint ?? .accentColor : SeriesColor.first
    }

    private func rowName(_ name: String, index: Int, showsDot: Bool) -> some View {
        HStack(spacing: Self.detailSpacing) {
            if showsDot, let color = SeriesColor.row(index) {
                Circle()
                    .fill(color)
                    .frame(width: Self.dotSize, height: Self.dotSize)
            }
            Text(name)
                .foregroundStyle(.secondary)
        }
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
            ForEach(Array(zip(detailNames, value.detailValues).enumerated()), id: \.offset) { index, row in
                LabeledContent {
                    Text(row.1)
                        .monospacedDigit()
                } label: {
                    rowName(row.0, index: index, showsDot: value.secondHistoryFraction != nil)
                }
            }
        }
        .font(.caption)
        .labeledContentStyle(SpreadLabeledContentStyle())
    }
}
