import SwiftUI

@main
struct SwarxApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var appDelegate

    var body: some Scene {
        Settings {
            SettingsView(
                settings: appDelegate.settings, launchAtLogin: appDelegate.launchAtLogin,
                updates: appDelegate.updates)
        }
    }
}
