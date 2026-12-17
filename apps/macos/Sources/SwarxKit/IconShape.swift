import CoreGraphics

public struct IconShape: Sendable, Equatable {
    public let kind: IconShapeKind
    public let left: CGFloat
    public let top: CGFloat
    public let right: CGFloat
    public let bottom: CGFloat
    public let radius: CGFloat

    public static func box(_ left: CGFloat, _ top: CGFloat, _ right: CGFloat, _ bottom: CGFloat, radius: CGFloat)
        -> IconShape
    {
        IconShape(kind: .box, left: left, top: top, right: right, bottom: bottom, radius: radius)
    }

    public static func line(_ startX: CGFloat, _ startY: CGFloat, _ endX: CGFloat, _ endY: CGFloat) -> IconShape {
        IconShape(kind: .line, left: startX, top: startY, right: endX, bottom: endY, radius: 0)
    }

    public static func circle(_ left: CGFloat, _ top: CGFloat, _ right: CGFloat, _ bottom: CGFloat) -> IconShape {
        IconShape(kind: .circle, left: left, top: top, right: right, bottom: bottom, radius: 0)
    }

    public static func dot(_ left: CGFloat, _ top: CGFloat, _ right: CGFloat, _ bottom: CGFloat) -> IconShape {
        IconShape(kind: .dot, left: left, top: top, right: right, bottom: bottom, radius: 0)
    }

    public func frame(scale: CGFloat) -> CGRect {
        CGRect(x: left * scale, y: top * scale, width: (right - left) * scale, height: (bottom - top) * scale)
    }
}
