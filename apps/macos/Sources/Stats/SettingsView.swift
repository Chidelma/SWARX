import StatsBridge
import StatsKit
import SwiftUI

struct SettingsView: View {
    private static var width: CGFloat { 360 }
    let settings: SettingsModel
    let launchAtLogin: LaunchAtLogin

    var body: some View {
        Form {
            Section {
                Toggle(StatsText.launchAtLogin, isOn: launchBinding)
                note(launchAtLogin.message)
            }
            Section(StatsText.menuBar) {
                Toggle(StatsText.showIcons, isOn: iconsBinding)
                Toggle(StatsText.flashOnJump, isOn: flashBinding)
                ForEach(MeterChoice.all, id: \.self) { meter in
                    Toggle(meter.title, isOn: shownBinding(meter))
                }
                Text(StatsText.moveHint)
                    .font(.footnote)
                    .foregroundStyle(.secondary)
                note(settings.saveError)
            }
        }
        .formStyle(.grouped)
        .frame(width: Self.width)
    }

    private var launchBinding: Binding<Bool> {
        Binding(get: { launchAtLogin.isEnabled }, set: { launchAtLogin.setEnabled($0) })
    }

    private var iconsBinding: Binding<Bool> {
        Binding(get: { settings.settings.showIcons }, set: { settings.setShowIcons($0) })
    }

    private var flashBinding: Binding<Bool> {
        Binding(get: { settings.settings.flashOnJump }, set: { settings.setFlashOnJump($0) })
    }

    private func shownBinding(_ meter: MeterChoice) -> Binding<Bool> {
        Binding(get: { settings.isShown(meter) }, set: { settings.setShown(meter, $0) })
    }

    @ViewBuilder
    private func note(_ text: String?) -> some View {
        if let text {
            Text(text)
                .font(.footnote)
                .foregroundStyle(.secondary)
        }
    }
}
