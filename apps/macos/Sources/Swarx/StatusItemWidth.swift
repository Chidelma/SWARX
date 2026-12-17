import AppKit
import SwarxBridge

@MainActor
enum StatusItemWidth {
    private static let widestPercent = "100%"
    private static let widestRate = "\u{2193}99.99 \u{2191}99.99 MB/s"
    private static let widestUsage = "100% 999.9 GB"
    private static let widestDisk = "100% \u{2193}99.99 \u{2191}99.99 MB/s"
    private static let widestCores = "100% 99.9 cores"

    static func widest(for meter: MeterChoice) -> String {
        switch meter {
        case .network:
            widestRate
        case .memory:
            widestUsage
        case .disk:
            widestDisk
        case .cpu, .gpu:
            widestCores
        case .battery:
            widestPercent
        }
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
