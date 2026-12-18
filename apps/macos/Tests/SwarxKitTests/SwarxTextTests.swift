import Foundation
import Testing

@testable import SwarxKit

struct SwarxTextTests {
    private static let missing = "MISSING"

    private static let keys = [
        "CPU",
        "GPU",
        "Memory",
        "Network",
        "Disk",
        "Drives",
        "Battery",
        "User",
        "System",
        "Memory in use",
        "Highest this session",
        "Used",
        "Pressure",
        "Download",
        "Upload",
        "Interface",
        "Read",
        "Write",
        "Free",
        "State",
        "Time remaining",
        "Processor cores",
        "Use per core",
        "Settings…",
        "Quit Swarx",
        "Launch at login",
        "Menu bar",
        "Show icons",
        "Flash CPU, GPU and Memory when they jump",
        "Hold Command and drag an item in the menu bar to move it.",
        "Allow Swarx in System Settings, General, Login Items.",
        "No readings yet",
        "System Overview",
        "CPU, memory, disk, battery and GPU use.",
        "%@ use",
        "Updated %@",
        "%@ cores",
        "Now",
        "Empty at %@",
        "Full at %@",
        "Updates",
        "Check for updates once a day",
        "Check now",
        "Checking for updates…",
        "Downloading and checking the package…",
        "The installer is open. Follow its steps to finish.",
        "The download does not match its checksum. Swarx deleted it.",
        "Update to %@",
        "Swarx is up to date. The newest version is %@.",
        "Version %@ is ready to install.",
        "GitHub answered with status %@.",
        "This address is not valid: %@",
    ]

    @Test(arguments: keys)
    func theCatalogHasTheKey(_ key: String) {
        let bundle = Bundle(for: SwarxText.self)
        #expect(bundle.localizedString(forKey: key, value: Self.missing, table: nil) != Self.missing)
    }

    @Test(arguments: keys)
    func theFrenchTableHasTheKey(_ key: String) {
        #expect(Self.french().localizedString(forKey: key, value: Self.missing, table: nil) != Self.missing)
    }

    @Test func theFrenchTableTranslatesTheText() {
        let text = Self.french().localizedString(forKey: "Launch at login", value: nil, table: nil)
        #expect(text == "Ouvrir à la connexion")
    }

    @Test func aFormatPutsTheValueIntoTheText() {
        #expect(SwarxText.meterUse("CPU") == "CPU use")
    }

    @Test func aPlainTextComesBackInEnglish() {
        #expect(SwarxText.launchAtLogin == "Launch at login")
    }

    private static func french() -> Bundle {
        let base = Bundle(for: SwarxText.self)
        let path = base.path(forResource: "fr", ofType: "lproj") ?? ""
        return Bundle(path: path) ?? base
    }
}
