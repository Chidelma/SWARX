import Foundation

enum AppVersion {
    private static let versionKey = "CFBundleShortVersionString"
    private static let unknownVersion = "0"
    private static let updateFolderName = "Updates"

    static var current: String {
        Bundle.main.object(forInfoDictionaryKey: versionKey) as? String ?? unknownVersion
    }

    static var updateFolder: URL {
        URL.cachesDirectory
            .appending(path: Bundle.main.bundleIdentifier ?? "Swarx")
            .appending(path: updateFolderName)
    }
}
