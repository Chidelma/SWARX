import Foundation

enum SettingsLocation {
    private static let relativePath = "Stats/settings.txt"

    static func path() -> String {
        URL.applicationSupportDirectory.appending(path: relativePath).path(percentEncoded: false)
    }
}
