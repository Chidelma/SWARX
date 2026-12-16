import AppKit
import StatsBridge

enum MenuBarTitle {
    static func text(_ text: String, level: MeterLevel) -> NSAttributedString {
        NSAttributedString(string: text, attributes: attributes(for: level))
    }

    private static func attributes(for level: MeterLevel) -> [NSAttributedString.Key: Any] {
        switch level {
        case .normal:
            return [:]
        case .high:
            return [.foregroundColor: NSColor.systemYellow]
        case .critical:
            return [.foregroundColor: NSColor.systemRed]
        }
    }
}
