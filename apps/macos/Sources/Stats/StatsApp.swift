import SwiftUI

@main
struct StatsApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var appDelegate

    var body: some Scene {
        Settings {
            SettingsView(settings: appDelegate.settings, launchAtLogin: appDelegate.launchAtLogin)
        }
    }
}
