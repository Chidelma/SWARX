import Foundation
import Testing

@testable import StatsKit

struct StatsTextTests {
    private static let missing = "MISSING"

    private static let keys = [
        "CPU",
        "GPU",
        "Memory",
        "Network",
        "Disk",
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
        "Devices",
        "Processor cores",
        "Use per core",
        "Settings…",
        "Quit Stats",
        "Launch at login",
        "Menu bar",
        "Show icons",
        "Flash CPU, GPU and Memory when they jump",
        "Hold Command and drag an item in the menu bar to move it.",
        "Allow Stats in System Settings, General, Login Items.",
        "No readings yet",
        "System Overview",
        "CPU, memory, disk, battery and GPU use.",
        "%@ use",
        "Updated %@",
        "%@ cores",
    ]

    @Test(arguments: keys)
    func theCatalogHasTheKey(_ key: String) {
        let bundle = Bundle(for: StatsText.self)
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
        #expect(StatsText.meterUse("CPU") == "CPU use")
    }

    @Test func aPlainTextComesBackInEnglish() {
        #expect(StatsText.launchAtLogin == "Launch at login")
    }

    private static func french() -> Bundle {
        let base = Bundle(for: StatsText.self)
        let path = base.path(forResource: "fr", ofType: "lproj") ?? ""
        return Bundle(path: path) ?? base
    }
}
