import SwarxBridge
import SwiftUI

struct ForecastGraphView: View {
    private static var spacing: CGFloat { 2 }
    let forecast: ChargeForecast
    let color: Color

    var body: some View {
        VStack(spacing: Self.spacing) {
            HistoryGraphView(points: forecast.points, color: color)
            HStack {
                Text(SwarxText.now)
                Spacer()
                Text(ForecastLabel.endText(forecast, from: .now))
            }
            .font(.caption2)
            .foregroundStyle(.secondary)
            .monospacedDigit()
        }
    }
}
