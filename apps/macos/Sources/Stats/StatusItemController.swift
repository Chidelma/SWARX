import AppKit
import StatsKit
import SwiftUI

@MainActor
final class StatusItemController: NSObject {
    private static let symbolName = "chart.bar.xaxis"
    private static let accessibilityName = "Stats"
    private static let refreshInterval = Duration.seconds(1)
    private let statusItem: NSStatusItem
    private let popover: NSPopover
    private let cpu: CpuLoadModel
    private var refreshTask: Task<Void, Never>?

    init(state: OverviewState, cpu: CpuLoadModel) {
        statusItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        popover = NSPopover()
        self.cpu = cpu
        super.init()
        configurePopover(state: state)
        configureButton()
        startRefreshing()
    }

    private func configurePopover(state: OverviewState) {
        popover.behavior = .transient
        popover.contentViewController = NSHostingController(rootView: OverviewView(state: state, cpu: cpu))
    }

    private func configureButton() {
        statusItem.button?.image = NSImage(
            systemSymbolName: Self.symbolName,
            accessibilityDescription: Self.accessibilityName
        )
        statusItem.button?.imagePosition = .imageLeading
        statusItem.button?.font = NSFont.monospacedDigitSystemFont(ofSize: NSFont.systemFontSize, weight: .regular)
        statusItem.button?.title = cpu.menuBarText
        statusItem.button?.target = self
        statusItem.button?.action = #selector(togglePopover(_:))
    }

    private func startRefreshing() {
        refreshTask = Task { [weak self] in
            while !Task.isCancelled {
                try? await Task.sleep(for: Self.refreshInterval)
                guard let self else { return }
                self.refresh()
            }
        }
    }

    private func refresh() {
        cpu.refresh()
        statusItem.button?.title = cpu.menuBarText
        statusItem.button?.setAccessibilityValue("CPU \(cpu.menuBarText)")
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
