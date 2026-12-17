import AppKit
import SwarxBridge

enum MenuBarTitle {
    private static let downArrow = "\u{2193}"
    private static let upArrow = "\u{2191}"

    static func text(_ text: String, level: MeterLevel) -> NSAttributedString {
        let title = NSMutableAttributedString(string: text)
        title.addAttributes(attributes(for: level), range: percentRange(in: text))
        color(downArrow, .systemBlue, in: title)
        color(upArrow, .systemPurple, in: title)
        return title
    }

    private static func percentRange(in text: String) -> NSRange {
        let whole = text as NSString
        let space = whole.range(of: " ")
        guard space.location != NSNotFound else { return NSRange(location: 0, length: whole.length) }
        return NSRange(location: 0, length: space.location)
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
