import AppKit
import StatsKit
import SwiftUI

@MainActor
final class StatusItemController: NSObject {
    private static let cpuSymbol = "cpu"
    private static let memorySymbol = "memorychip"
    private static let networkSymbol = "network"
    private static let diskSymbol = "internaldrive"
    private static let refreshInterval = Duration.seconds(1)
    private let diskItem: NSStatusItem
    private let networkItem: NSStatusItem
    private let memoryItem: NSStatusItem
    private let cpuItem: NSStatusItem
    private let popover: NSPopover
    private let meters: Meters
    private var refreshTask: Task<Void, Never>?

    init(state: OverviewState, meters: Meters) {
        diskItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        networkItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        memoryItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        cpuItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        popover = NSPopover()
        self.meters = meters
        super.init()
        configurePopover(state: state)
        configure(cpuItem, symbol: Self.cpuSymbol, name: "CPU")
        configure(memoryItem, symbol: Self.memorySymbol, name: "Memory")
        configure(networkItem, symbol: Self.networkSymbol, name: "Network")
        configure(diskItem, symbol: Self.diskSymbol, name: "Disk")
        showReadings()
        startRefreshing()
    }

    private func configurePopover(state: OverviewState) {
        popover.behavior = .transient
        popover.contentViewController = NSHostingController(rootView: OverviewView(state: state, meters: meters))
    }

    private func configure(_ item: NSStatusItem, symbol: String, name: String) {
        item.button?.image = NSImage(systemSymbolName: symbol, accessibilityDescription: name)
        item.button?.imagePosition = .imageLeading
        item.button?.font = NSFont.monospacedDigitSystemFont(ofSize: NSFont.systemFontSize, weight: .regular)
        item.button?.target = self
        item.button?.action = #selector(togglePopover(_:))
    }

    private func startRefreshing() {
        refreshTask = Task { [weak self] in
            while !Task.isCancelled {
                try? await Task.sleep(for: Self.refreshInterval)
                guard let self else { return }
                self.meters.refresh()
                self.showReadings()
            }
        }
    }

    private func showReadings() {
        show(meters.cpu.menuBarText, in: cpuItem, name: "CPU")
        show(meters.memory.menuBarText, in: memoryItem, name: "Memory")
        show(meters.network.menuBarText, in: networkItem, name: "Network")
        show(meters.disk.menuBarText, in: diskItem, name: "Disk")
    }

    private func show(_ text: String, in item: NSStatusItem, name: String) {
        item.button?.title = text
        item.button?.setAccessibilityValue("\(name) \(text)")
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
