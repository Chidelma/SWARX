import StatsBridge
import SwiftUI

public struct HistoryGraphShape: Shape {
    let points: [GraphCoordinate]

    public init(points: [GraphCoordinate]) {
        self.points = points
    }

    public func path(in rect: CGRect) -> Path {
        var path = Path()
        path.addLines(points.map { point(for: $0, in: rect) })
        path.closeSubpath()
        return path
    }

    private func point(for coordinate: GraphCoordinate, in rect: CGRect) -> CGPoint {
        CGPoint(x: rect.minX + (coordinate.x * rect.width), y: rect.minY + (coordinate.y * rect.height))
    }
}
