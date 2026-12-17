import Foundation

public final class SwarxText {
    public static var cpu: String { text("CPU") }
    public static var gpu: String { text("GPU") }
    public static var memory: String { text("Memory") }
    public static var network: String { text("Network") }
    public static var disk: String { text("Disk") }
    public static var drives: String { text("Drives") }
    public static var battery: String { text("Battery") }
    public static var user: String { text("User") }
    public static var system: String { text("System") }
    public static var memoryInUse: String { text("Memory in use") }
    public static var highestThisSession: String { text("Highest this session") }
    public static var used: String { text("Used") }
    public static var pressure: String { text("Pressure") }
    public static var download: String { text("Download") }
    public static var upload: String { text("Upload") }
    public static var interface: String { text("Interface") }
    public static var read: String { text("Read") }
    public static var write: String { text("Write") }
    public static var free: String { text("Free") }
    public static var state: String { text("State") }
    public static var timeRemaining: String { text("Time remaining") }
    public static var now: String { text("Now") }
    public static var processorCores: String { text("Processor cores") }
    public static var usePerCore: String { text("Use per core") }
    public static var settings: String { text("Settings…") }
    public static var quitSwarx: String { text("Quit Swarx") }
    public static var launchAtLogin: String { text("Launch at login") }
    public static var menuBar: String { text("Menu bar") }
    public static var showIcons: String { text("Show icons") }
    public static var flashOnJump: String { text("Flash CPU, GPU and Memory when they jump") }
    public static var moveHint: String { text("Hold Command and drag an item in the menu bar to move it.") }
    public static var loginApproval: String { text("Allow Swarx in System Settings, General, Login Items.") }
    public static var noReadingsYet: String { text("No readings yet") }
    public static var widgetName: String { text("System Overview") }
    public static var widgetSummary: String { text("CPU, memory, disk, battery and GPU use.") }
    public static func meterUse(_ title: String) -> String { text("\(title) use") }
    public static func coreCount(_ count: String) -> String { text("\(count) cores") }
    public static func updated(_ time: String) -> String { text("Updated \(time)") }
    public static func emptyAt(_ time: String) -> String { text("Empty at \(time)") }
    public static func fullAt(_ time: String) -> String { text("Full at \(time)") }

    private static func text(_ key: String.LocalizationValue) -> String {
        String(localized: key, bundle: Bundle(for: SwarxText.self))
    }
}
