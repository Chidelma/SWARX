import AppKit
import SwarxBridge
import SwarxKit
import SwiftUI

@MainActor
final class StatusItemController: NSObject {
    private static let refreshInterval = Duration.seconds(1)
    private static let refreshTolerance = Duration.milliseconds(100)
    private static let flashColor = NSColor.systemOrange
    private let batteryItem: NSStatusItem?
    private let diskItem: NSStatusItem
    private let networkItem: NSStatusItem
    private let memoryItem: NSStatusItem
    private let gpuItem: NSStatusItem
    private let cpuItem: NSStatusItem
    private let popover: NSPopover
    private let meters: Meters
    private let settings: SettingsModel
    private var refreshTask: Task<Void, Never>?

    init(state: OverviewState, meters: Meters, settings: SettingsModel) {
        batteryItem = Self.makeBatteryItem(hasBattery: meters.hasBattery)
        diskItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        networkItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        memoryItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        gpuItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        cpuItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        popover = NSPopover()
        self.meters = meters
        self.settings = settings
        super.init()
        configurePopover(state: state)
        configure(cpuItem, symbol: MeterSymbol.cpu, id: "CPU", title: SwarxText.cpu)
        configure(gpuItem, symbol: MeterSymbol.gpu, id: "GPU", title: SwarxText.gpu)
        configure(memoryItem, symbol: MeterSymbol.memory, id: "Memory", title: SwarxText.memory)
        configure(networkItem, symbol: MeterSymbol.network, id: "Network", title: SwarxText.network)
        configure(diskItem, symbol: MeterSymbol.disk, id: "Disk", title: SwarxText.disk)
        configureBattery()
        showReadings()
        startRefreshing()
    }

    private func configurePopover(state: OverviewState) {
        popover.behavior = .transient
        popover.contentViewController = NSHostingController(rootView: OverviewView(state: state, meters: meters))
    }

    private func configure(_ item: NSStatusItem, symbol: String, id: String, title: String) {
        item.autosaveName = "Swarx \(id)"
        item.button?.image = NSImage(systemSymbolName: symbol, accessibilityDescription: title)
        item.button?.imagePosition = .imageLeading
        item.button?.imageHugsTitle = true
        item.button?.alignment = .center
        item.button?.font = NSFont.monospacedDigitSystemFont(ofSize: NSFont.systemFontSize, weight: .regular)
        item.button?.target = self
        item.button?.action = #selector(togglePopover(_:))
    }

    private func startRefreshing() {
        refreshTask = Task { [weak self] in
            while !Task.isCancelled {
                try? await Task.sleep(for: Self.refreshInterval, tolerance: Self.refreshTolerance)
                guard let self else { return }
                self.meters.refresh()
                self.showReadings()
            }
        }
    }

    private func showReadings() {
        show(meters.cpu, in: cpuItem, title: SwarxText.cpu)
        show(meters.gpu, in: gpuItem, title: SwarxText.gpu)
        show(meters.memory, in: memoryItem, title: SwarxText.memory)
        show(meters.network, in: networkItem, title: SwarxText.network)
        show(meters.disk, in: diskItem, title: SwarxText.disk)
        showBattery()
        applySettings()
        flashJumps()
    }

    private func flashJumps() {
        flash(cpuItem, when: meters.cpu.jumped)
        flash(gpuItem, when: meters.gpu.jumped)
        flash(memoryItem, when: meters.memory.jumped)
    }

    private func flash(_ item: NSStatusItem, when jumped: Bool) {
        item.button?.contentTintColor = jumped && settings.settings.flashOnJump ? Self.flashColor : nil
    }

    private func applySettings() {
        apply(to: cpuItem, meter: .cpu)
        apply(to: gpuItem, meter: .gpu)
        apply(to: memoryItem, meter: .memory)
        apply(to: networkItem, meter: .network)
        apply(to: diskItem, meter: .disk)
        applyToBattery()
    }

    private func applyToBattery() {
        guard let batteryItem else { return }
        apply(to: batteryItem, meter: .battery)
    }

    private func apply(to item: NSStatusItem, meter: MeterChoice) {
        item.isVisible = settings.isShown(meter)
        let position: NSControl.ImagePosition = settings.settings.showIcons ? .imageLeading : .noImage
        guard item.button?.imagePosition != position || item.length == NSStatusItem.variableLength else { return }
        item.button?.imagePosition = position
        StatusItemWidth.fit(item, widest: StatusItemWidth.widest(for: meter))
    }

    private static func makeBatteryItem(hasBattery: Bool) -> NSStatusItem? {
        guard hasBattery else { return nil }
        return NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
    }

    private func configureBattery() {
        guard let batteryItem else { return }
        configure(batteryItem, symbol: MeterSymbol.battery, id: "Battery", title: SwarxText.battery)
    }

    private func showBattery() {
        guard let batteryItem else { return }
        show(meters.battery, in: batteryItem, title: SwarxText.battery)
    }

    private func show<Value: MeterReading>(_ model: ReadingModel<Value>, in item: NSStatusItem, title: String) {
        let text = model.menuBarText
        item.button?.attributedTitle = MenuBarTitle.text(text, level: model.level)
        StatusItemWidth.grow(item)
        item.button?.setAccessibilityValue("\(title) \(text)")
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
