import Foundation
import SwarxBridge
import SwarxKit
import Testing

@MainActor
struct SettingsModelTests {
    private static func temporaryPath() -> String {
        FileManager.default.temporaryDirectory
            .appending(path: "swarx-settings-\(UUID().uuidString)/settings.txt")
            .path(percentEncoded: false)
    }

    @Test func showsEveryMeterAtFirst() {
        let model = SettingsModel(store: SettingsStore(path: Self.temporaryPath()))
        #expect(MeterChoice.all.allSatisfy { model.isShown($0) })
        #expect(model.settings.showIcons)
    }

    @Test func remembersHiddenMetersAndIcons() {
        let path = Self.temporaryPath()
        let model = SettingsModel(store: SettingsStore(path: path))
        model.setShown(.gpu, false)
        model.setShowIcons(false)
        let reloaded = SettingsModel(store: SettingsStore(path: path))
        #expect(!reloaded.isShown(.gpu))
        #expect(reloaded.isShown(.cpu))
        #expect(!reloaded.settings.showIcons)
        #expect(reloaded.saveError == nil)
    }

    @Test func remembersTheFlashChoice() {
        let path = Self.temporaryPath()
        let model = SettingsModel(store: SettingsStore(path: path))
        #expect(model.settings.flashOnJump)
        model.setFlashOnJump(false)
        #expect(!SettingsModel(store: SettingsStore(path: path)).settings.flashOnJump)
    }

    @Test func remembersTheUpdateChoice() {
        let path = Self.temporaryPath()
        let model = SettingsModel(store: SettingsStore(path: path))
        #expect(model.settings.checkUpdates)
        model.setCheckUpdates(false)
        #expect(!SettingsModel(store: SettingsStore(path: path)).settings.checkUpdates)
    }

    @Test func showsAMeterAgain() {
        let model = SettingsModel(store: SettingsStore(path: Self.temporaryPath()))
        model.setShown(.disk, false)
        model.setShown(.disk, true)
        #expect(model.isShown(.disk))
        #expect(model.settings.hiddenMeters.isEmpty)
    }

    @Test func namesEachMeter() {
        #expect(MeterChoice.all.map(\.title) == ["CPU", "GPU", "Memory", "Network", "Disk", "Battery"])
        #expect(MeterChoice.menuBar.contains(.battery) == false)
    }
}
