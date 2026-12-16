import Foundation

enum SettingsLocation {
    private static let relativePath = "Swarx/settings.txt"

    static func path() -> String {
        URL.applicationSupportDirectory.appending(path: relativePath).path(percentEncoded: false)
    }
}
