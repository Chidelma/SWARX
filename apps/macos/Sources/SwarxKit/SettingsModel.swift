import Observation
import SwarxBridge

@MainActor
@Observable
public final class SettingsModel {
    public private(set) var settings: AppSettings
    public private(set) var saveError: String?
    @ObservationIgnored private let store: SettingsStore

    public init(store: SettingsStore) {
        self.store = store
        settings = store.load()
    }

    public func isShown(_ meter: MeterChoice) -> Bool {
        !settings.hiddenMeters.contains(meter)
    }

    public func setShown(_ meter: MeterChoice, _ shown: Bool) {
        settings.hiddenMeters = Self.hiddenMeters(settings.hiddenMeters, changing: meter, shown: shown)
        save()
    }

    public func setShowIcons(_ showIcons: Bool) {
        settings.showIcons = showIcons
        save()
    }

    public func setFlashOnJump(_ flashOnJump: Bool) {
        settings.flashOnJump = flashOnJump
        save()
    }

    public func setCheckUpdates(_ checkUpdates: Bool) {
        settings.checkUpdates = checkUpdates
        save()
    }

    private func save() {
        do {
            try store.save(settings: settings)
            saveError = nil
        } catch {
            saveError = BridgeErrorText.message(for: error)
        }
    }

    private static func hiddenMeters(
        _ hidden: [MeterChoice], changing meter: MeterChoice, shown: Bool
    ) -> [MeterChoice] {
        let others = hidden.filter { $0 != meter }
        return shown ? others : others + [meter]
    }
}
