import StatsBridge
import SwiftUI

struct HistoryGraphView: View {
    private static var height: CGFloat { 36 }
    private static var cornerRadius: CGFloat { 6 }
    private static var topOpacity: Double { 0.55 }
    private static var bottomOpacity: Double { 0.15 }
    let points: [GraphCoordinate]
    let color: Color
    var secondPoints: [GraphCoordinate] = []
    var secondColor = SeriesColor.upload

    var body: some View {
        ZStack {
            HistoryGraphShape(points: points)
                .fill(fill(color))
            HistoryGraphShape(points: secondPoints)
                .fill(fill(secondColor))
        }
        .frame(height: Self.height)
        .background(.quaternary, in: shape)
        .clipShape(shape)
        .accessibilityHidden(true)
    }

    private var shape: RoundedRectangle {
        RoundedRectangle(cornerRadius: Self.cornerRadius)
    }

    private func fill(_ color: Color) -> LinearGradient {
        LinearGradient(
            colors: [color.opacity(Self.topOpacity), color.opacity(Self.bottomOpacity)],
            startPoint: .top, endPoint: .bottom)
    }
}
