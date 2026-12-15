import AppKit
import StatsKit
import SwiftUI

@MainActor
final class StatusItemController: NSObject {
    private static let symbolName = "chart.bar.xaxis"
    private static let accessibilityName = "Stats"
    private let statusItem: NSStatusItem
    private let popover: NSPopover

    init(state: OverviewState) {
        statusItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
        popover = NSPopover()
        super.init()
        configurePopover(state: state)
        configureButton()
    }

    private func configurePopover(state: OverviewState) {
        popover.behavior = .transient
        popover.contentViewController = NSHostingController(rootView: OverviewView(state: state))
    }

    private func configureButton() {
        statusItem.button?.image = NSImage(
            systemSymbolName: Self.symbolName,
            accessibilityDescription: Self.accessibilityName
        )
        statusItem.button?.target = self
        statusItem.button?.action = #selector(togglePopover(_:))
    }

    @objc private func togglePopover(_ sender: NSStatusBarButton) {
        if popover.isShown {
            popover.performClose(sender)
            return
        }
        popover.show(relativeTo: sender.bounds, of: sender, preferredEdge: .minY)
        NSApplication.shared.activate()
    }
}
