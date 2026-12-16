import AppKit
import SwiftUI

public enum MeterIconImage {
    public static let pointSize: CGFloat = 16

    public static func image(_ shapes: [IconShape], description: String) -> NSImage {
        let image = NSImage(size: NSSize(width: pointSize, height: pointSize), flipped: true) { bounds in
            draw(shapes, scale: bounds.width / MeterIcon.gridSize)
            return true
        }
        image.isTemplate = true
        image.accessibilityDescription = description
        return image
    }

    public static func view(_ shapes: [IconShape], description: String) -> Image {
        Image(nsImage: image(shapes, description: description))
    }

    private static func draw(_ shapes: [IconShape], scale: CGFloat) {
        NSColor.black.set()
        for shape in shapes {
            draw(shape, scale: scale)
        }
    }

    private static func draw(_ shape: IconShape, scale: CGFloat) {
        let frame = shape.frame(scale: scale)
        switch shape.kind {
        case .box:
            stroke(
                NSBezierPath(roundedRect: frame, xRadius: shape.radius * scale, yRadius: shape.radius * scale), scale)
        case .line:
            stroke(line(shape, scale: scale), scale)
        case .circle:
            stroke(NSBezierPath(ovalIn: frame), scale)
        case .dot:
            NSBezierPath(ovalIn: frame).fill()
        }
    }

    private static func line(_ shape: IconShape, scale: CGFloat) -> NSBezierPath {
        let path = NSBezierPath()
        path.move(to: NSPoint(x: shape.left * scale, y: shape.top * scale))
        path.line(to: NSPoint(x: shape.right * scale, y: shape.bottom * scale))
        return path
    }

    private static func stroke(_ path: NSBezierPath, _ scale: CGFloat) {
        path.lineWidth = MeterIcon.strokeWidth * scale
        path.lineCapStyle = .round
        path.lineJoinStyle = .round
        path.stroke()
    }
}
