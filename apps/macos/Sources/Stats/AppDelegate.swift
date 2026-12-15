import AppKit
import StatsBridge
import StatsKit

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate {
    private var statusItemController: StatusItemController?

    func applicationDidFinishLaunching(_ notification: Notification) {
        let loader = OverviewLoader(service: HostService())
        let cpu = CpuLoadModel { try CpuMonitor() }
        statusItemController = StatusItemController(state: loader.load(), cpu: cpu)
    }
}
