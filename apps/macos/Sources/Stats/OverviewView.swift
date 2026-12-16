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
            MeterSectionView(
                title: StatsText.cpu, detailNames: [StatsText.user, StatsText.system], model: meters.cpu)
            Divider()
            MeterSectionView(
                title: StatsText.gpu, detailNames: [StatsText.memoryInUse, StatsText.highestThisSession],
                model: meters.gpu)
            Divider()
            MeterSectionView(
                title: StatsText.memory, detailNames: [StatsText.used, StatsText.pressure], model: meters.memory)
            Divider()
            MeterSectionView(
                title: StatsText.network, detailNames: [StatsText.interface, StatsText.downloadUpload],
                model: meters.network)
            Divider()
            MeterSectionView(
                title: StatsText.disk, detailNames: [StatsText.free, StatsText.readWrite], model: meters.disk)
            Divider()
            MeterSectionView(
                title: StatsText.battery, detailNames: [StatsText.state, StatsText.timeRemaining],
                model: meters.battery)
            Divider()
            DeviceListSectionView(model: meters.devices)
            Divider()
            HStack {
                SettingsLink {
                    Text(StatsText.settings)
                }
                .simultaneousGesture(TapGesture().onEnded { NSApplication.shared.activate() })
                Spacer()
                Button(StatsText.quitStats) {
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
