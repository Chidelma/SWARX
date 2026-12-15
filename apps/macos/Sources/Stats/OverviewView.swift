import StatsKit
import SwiftUI

struct OverviewView: View {
    private static let width: CGFloat = 280
    private static let spacing: CGFloat = 12
    private static let warningSymbol = "exclamationmark.triangle"
    let state: OverviewState
    let meters: Meters

    var body: some View {
        VStack(alignment: .leading, spacing: Self.spacing) {
            content
            Divider()
            MeterSectionView(title: "CPU", detailNames: ["User", "System"], model: meters.cpu)
            Divider()
            MeterSectionView(
                title: "GPU", detailNames: ["Memory in use", "Highest this session"], model: meters.gpu)
            Divider()
            MeterSectionView(title: "Memory", detailNames: ["Used", "Pressure"], model: meters.memory)
            Divider()
            MeterSectionView(title: "Network", detailNames: ["Interface", "Download / upload"], model: meters.network)
            Divider()
            MeterSectionView(title: "Disk", detailNames: ["Free", "Read / write"], model: meters.disk)
            Divider()
            MeterSectionView(title: "Battery", detailNames: ["State", "Time remaining"], model: meters.battery)
            Divider()
            DeviceListSectionView(model: meters.devices)
            Divider()
            HStack {
                SettingsLink {
                    Text("Settings…")
                }
                .simultaneousGesture(TapGesture().onEnded { NSApplication.shared.activate() })
                Spacer()
                Button("Quit Stats") {
                    NSApplication.shared.terminate(nil)
                }
                .keyboardShortcut("q")
            }
        }
        .padding()
        .frame(width: Self.width)
    }

    @ViewBuilder
    private var content: some View {
        switch state {
        case .loaded(let overview):
            HostDetailsView(overview: overview)
        case .failed(let message):
            Label(message, systemImage: Self.warningSymbol)
                .foregroundStyle(.secondary)
        }
    }
}
