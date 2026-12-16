import AppKit
import StatsBridge

@MainActor
enum StatusItemWidth {
    private static let widestPercent = "100%"
    private static let widestRate = "\u{2193}99.99 \u{2191}99.99 MB/s"

    static func widest(for meter: MeterChoice) -> String {
        meter == .network ? widestRate : widestPercent
    }

    static func fit(_ item: NSStatusItem, widest: String) {
        guard let button = item.button else { return }
        let title = button.attributedTitle
        button.title = widest
        item.length = button.fittingSize.width.rounded(.up)
        button.attributedTitle = title
    }

    static func grow(_ item: NSStatusItem) {
        guard let button = item.button, item.length != NSStatusItem.variableLength else { return }
        item.length = max(item.length, button.fittingSize.width.rounded(.up))
    }
}
