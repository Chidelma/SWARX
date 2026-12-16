import AppKit
import SwarxBridge

enum MenuBarTitle {
    private static let downArrow = "\u{2193}"
    private static let upArrow = "\u{2191}"

    static func text(_ text: String, level: MeterLevel) -> NSAttributedString {
        let title = NSMutableAttributedString(string: text, attributes: attributes(for: level))
        color(downArrow, .systemBlue, in: title)
        color(upArrow, .systemPurple, in: title)
        return title
    }

    private static func color(_ arrow: String, _ color: NSColor, in title: NSMutableAttributedString) {
        let range = (title.string as NSString).range(of: arrow)
        guard range.location != NSNotFound else { return }
        title.addAttribute(.foregroundColor, value: color, range: range)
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
