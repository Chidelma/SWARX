import AppKit
import SwarxBridge
import SwarxKit

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate {
    lazy var settings = SettingsModel(store: SettingsStore(path: SettingsLocation.path()))
    lazy var launchAtLogin = LaunchAtLogin()
    private var statusItemController: StatusItemController?

    func applicationDidFinishLaunching(_ notification: Notification) {
        let loader = OverviewLoader(service: HostService())
        statusItemController = StatusItemController(
            state: loader.load(), meters: Meters.start(), settings: settings)
    }
}
