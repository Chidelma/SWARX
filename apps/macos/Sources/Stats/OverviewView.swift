import StatsKit
import SwiftUI

struct OverviewView: View {
    private static let width: CGFloat = 600
    private static let spacing: CGFloat = 12
    private static let columnSpacing: CGFloat = 24
    private static let warningSymbol = "exclamationmark.triangle"
    let state: OverviewState
    let meters: Meters

    var body: some View {
        VStack(alignment: .leading, spacing: Self.spacing) {
            Grid(alignment: .topLeading, horizontalSpacing: Self.columnSpacing, verticalSpacing: Self.spacing) {
                GridRow {
                    content
                        .frame(maxWidth: .infinity, alignment: .leading)
                    DeviceListSectionView(model: meters.devices)
                        .frame(maxWidth: .infinity, alignment: .leading)
                }
                Divider()
                GridRow {
                    MeterSectionView(
                        title: StatsText.cpu, detailNames: [StatsText.user, StatsText.system], model: meters.cpu)
                    MeterSectionView(
                        title: StatsText.gpu, detailNames: [StatsText.memoryInUse, StatsText.highestThisSession],
                        model: meters.gpu)
                }
                Divider()
                GridRow {
                    MeterSectionView(
                        title: StatsText.memory, detailNames: [StatsText.used, StatsText.pressure],
                        model: meters.memory)
                    MeterSectionView(
                        title: StatsText.network, detailNames: [StatsText.interface, StatsText.downloadUpload],
                        model: meters.network)
                }
                Divider()
                GridRow {
                    MeterSectionView(
                        title: StatsText.disk, detailNames: [StatsText.free, StatsText.readWrite], model: meters.disk)
                    MeterSectionView(
                        title: StatsText.battery, detailNames: [StatsText.state, StatsText.timeRemaining],
                        model: meters.battery)
                }
            }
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
        .labeledContentStyle(SpreadLabeledContentStyle())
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
