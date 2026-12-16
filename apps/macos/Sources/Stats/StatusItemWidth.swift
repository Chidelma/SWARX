import AppKit
import StatsBridge

@MainActor
enum StatusItemWidth {
    private static let widestPercent = "100%"
    private static let widestRate = "\u{2193}999.99 MB/s \u{2191}999.99 MB/s"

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
}
