import StatsBridge
import SwiftUI

struct HistoryGraphView: View {
    private static var height: CGFloat { 36 }
    private static var cornerRadius: CGFloat { 6 }
    private static var topOpacity: Double { 0.55 }
    private static var bottomOpacity: Double { 0.15 }
    let points: [GraphCoordinate]

    var body: some View {
        HistoryGraphShape(points: points)
            .fill(fill)
            .frame(height: Self.height)
            .background(.quaternary, in: shape)
            .clipShape(shape)
            .accessibilityHidden(true)
    }

    private var shape: RoundedRectangle {
        RoundedRectangle(cornerRadius: Self.cornerRadius)
    }

    private var fill: LinearGradient {
        LinearGradient(
            colors: [Color.accentColor.opacity(Self.topOpacity), Color.accentColor.opacity(Self.bottomOpacity)],
            startPoint: .top, endPoint: .bottom)
    }
}
